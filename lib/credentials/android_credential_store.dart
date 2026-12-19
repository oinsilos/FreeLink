import 'dart:io';
import 'dart:typed_data';
import 'dart:convert' show utf8;

import 'package:crypto/crypto.dart';
import 'package:flutter/services.dart';
import 'package:path_provider/path_provider.dart';

enum CredentialError { notFound, invalidInput, unavailable }

class CredentialException implements Exception {
  const CredentialException(this.code);
  final CredentialError code;

  @override
  String toString() => 'CredentialException(${code.name})';
}

abstract interface class CredentialStore {
  Future<void> put(String key, Uint8List value);
  Future<Uint8List> get(String key);
  Future<bool> delete(String key);
}

class AndroidCredentialStore implements CredentialStore {
  AndroidCredentialStore({
    Future<Directory> Function()? directoryProvider,
    this.channel = const MethodChannel('dev.freelink/credentials'),
  }) : _directoryProvider = directoryProvider ?? getApplicationSupportDirectory;

  final Future<Directory> Function() _directoryProvider;
  final MethodChannel channel;

  Uint8List _identity(String key) {
    if (key.isEmpty || key.contains('\u0000')) {
      throw const CredentialException(CredentialError.invalidInput);
    }
    return Uint8List.fromList(sha256.convert(utf8.encode(key)).bytes);
  }

  Future<File> _record(Uint8List identity) async {
    final root = await _directoryProvider();
    return File('${root.path}/credentials/${Digest(identity)}.credential');
  }

  bool _validBlob(Uint8List blob) =>
      blob.length >= 30 && blob[0] == 1 && blob[1] == 12;

  Future<Uint8List> _invoke(
    String method,
    Uint8List identity,
    Uint8List bytes,
  ) async {
    final result = await channel.invokeMethod<Uint8List>(method, {
      'version': 1,
      'key': identity,
      'bytes': bytes,
    });
    if (result is! Uint8List) {
      throw const CredentialException(CredentialError.unavailable);
    }
    return result;
  }

  @override
  Future<void> put(String key, Uint8List value) async {
    final identity = _identity(key);
    Directory? temporary;
    try {
      final blob = await _invoke('encrypt', identity, value);
      if (!_validBlob(blob)) {
        throw const CredentialException(CredentialError.unavailable);
      }
      final record = await _record(identity);
      await record.parent.create(recursive: true);
      temporary = await record.parent.createTemp('.pending-');
      final pending = File('${temporary.path}/record');
      await pending.writeAsBytes([1, ...identity, ...blob], flush: true);
      await pending.rename(record.path);
    } catch (_) {
      throw const CredentialException(CredentialError.unavailable);
    } finally {
      if (temporary != null) {
        try {
          await temporary.delete(recursive: true);
        } on FileSystemException {
          // Cleanup failure must not hide an already committed write.
        }
      }
    }
  }

  @override
  Future<Uint8List> get(String key) async {
    final identity = _identity(key);
    try {
      final record = await _record(identity);
      if (!await record.exists()) {
        throw const CredentialException(CredentialError.notFound);
      }
      final envelope = await record.readAsBytes();
      if (envelope.length < 63 || envelope[0] != 1) {
        throw const CredentialException(CredentialError.unavailable);
      }
      for (var i = 0; i < identity.length; i++) {
        if (envelope[i + 1] != identity[i]) {
          throw const CredentialException(CredentialError.unavailable);
        }
      }
      final blob = Uint8List.sublistView(envelope, 33);
      if (!_validBlob(blob)) {
        throw const CredentialException(CredentialError.unavailable);
      }
      return await _invoke('decrypt', identity, blob);
    } on CredentialException {
      rethrow;
    } catch (_) {
      throw const CredentialException(CredentialError.unavailable);
    }
  }

  @override
  Future<bool> delete(String key) async {
    final identity = _identity(key);
    try {
      final record = await _record(identity);
      if (!await record.exists()) return false;
      await record.delete();
      return true;
    } catch (_) {
      throw const CredentialException(CredentialError.unavailable);
    }
  }
}
