import 'dart:convert';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:freelink/credentials/android_credential_store.dart';

const _key = 'account-secret-key';
const _digest =
    'e27696ec8d56067cc3f00ceb2c2abcd121a1853f6bfed7405a43064956761dd7';
const _otherKey = 'other-account';
const _otherDigest =
    '9cff50fbb33c317dbdcd821864e4347bfd3060b179370769705540e8a7799f61';
const _channel = MethodChannel('dev.freelink/credentials');

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  late Directory root;
  late AndroidCredentialStore store;
  late _FakeCipher cipher;
  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  Directory records() => Directory('${root.path}/credentials');
  File record([String digest = _digest]) =>
      File('${records().path}/$digest.credential');

  setUp(() async {
    root = await Directory.systemTemp.createTemp('freelink-credentials-test-');
    cipher = _FakeCipher();
    messenger.setMockMethodCallHandler(_channel, cipher.handle);
    store = AndroidCredentialStore(
      directoryProvider: () async => root,
      channel: _channel,
    );
  });

  tearDown(() async {
    messenger.setMockMethodCallHandler(_channel, null);
    if (await root.exists()) {
      await root.delete(recursive: true);
    }
  });

  test('缺失读取为 notFound，删除与重复删除返回 false', () async {
    await expectLater(
      store.get(_key),
      throwsA(_error(CredentialError.notFound)),
    );
    expect(await store.delete(_key), isFalse);
    expect(await store.delete(_key), isFalse);
    expect(cipher.calls, isEmpty);
  });

  test('二进制凭据支持 CRUD、覆盖和不同键隔离', () async {
    final first = Uint8List.fromList(List<int>.generate(256, (i) => i));
    final second = Uint8List.fromList([255, 0, 128, 10, 0]);
    await store.put(_key, first);
    await store.put(_otherKey, second);
    expect(await store.get(_key), orderedEquals(first));
    expect(await store.get(_otherKey), orderedEquals(second));

    final replacement = Uint8List.fromList([0, 254, 1, 128]);
    await store.put(_key, replacement);
    expect(await store.get(_key), orderedEquals(replacement));
    expect(await store.get(_otherKey), orderedEquals(second));
    expect(await store.delete(_key), isTrue);
    expect(await store.delete(_key), isFalse);
    await expectLater(
      store.get(_key),
      throwsA(_error(CredentialError.notFound)),
    );
    expect(await store.get(_otherKey), orderedEquals(second));
  });

  test('空字节值是有效凭据', () async {
    await store.put(_key, Uint8List(0));
    expect(await store.get(_key), isEmpty);
    expect(await store.delete(_key), isTrue);
  });

  test('新 store 实例从同一目录读取持久记录', () async {
    final value = Uint8List.fromList([0, 128, 255, 42]);
    await store.put(_key, value);
    final reopened = AndroidCredentialStore(
      directoryProvider: () async => root,
      channel: _channel,
    );
    expect(await reopened.get(_key), orderedEquals(value));
    expect(await reopened.delete(_key), isTrue);
    await expectLater(
      store.get(_key),
      throwsA(_error(CredentialError.notFound)),
    );
  });

  test('磁盘只保存版本、SHA256 身份及原生 blob，不保存原始键或明文', () async {
    final value = Uint8List.fromList(
      utf8.encode('distinct-plaintext-secret-42'),
    );
    await store.put(_key, value);
    final bytes = await record().readAsBytes();
    expect(bytes, orderedEquals([1, ..._hex(_digest), ...cipher.blobs.single]));

    final files = await root.list(recursive: true, followLinks: false).toList();
    expect(files.whereType<File>().map((file) => file.uri), [record().uri]);
    for (final entity in files) {
      expect(entity.path, isNot(contains(_key)));
      if (entity is File) {
        final content = await entity.readAsBytes();
        expect(_containsBytes(content, utf8.encode(_key)), isFalse);
        expect(_containsBytes(content, value), isFalse);
      }
    }
  });

  test('原生通道收到版本、UTF8 键摘要和字节，而不是原始键', () async {
    const unicodeKey = '账户密钥';
    const unicodeDigest =
        '12d0a47c6acd2c318f4022e5174de7f66461b82554206899e24e29ccf0658d89';
    final value = Uint8List.fromList([0, 255, 128]);
    await store.put(unicodeKey, value);
    expect(await store.get(unicodeKey), orderedEquals(value));
    expect(cipher.calls.map((call) => call.method), ['encrypt', 'decrypt']);
    for (final call in cipher.calls) {
      final args = call.arguments as Map;
      expect(args.keys, unorderedEquals(['version', 'key', 'bytes']));
      expect(args['version'], 1);
      expect(args['key'], isA<Uint8List>());
      expect(args['key'], orderedEquals(_hex(unicodeDigest)));
      expect(args['bytes'], isA<Uint8List>());
      expect(args.values, isNot(contains(unicodeKey)));
    }
    expect(
      (cipher.calls.first.arguments as Map)['bytes'],
      orderedEquals(value),
    );
    expect(
      (cipher.calls.last.arguments as Map)['bytes'],
      orderedEquals(cipher.blobs.single),
    );
    expect(await record(unicodeDigest).exists(), isTrue);
  });

  for (final entry in <String, String>{
    '../../escaped-secret':
        'b626e7ce9db6ce9cf90d1728d0e34ee3aafd8658972f8132e8a3832c24c0a94c',
    r'..\escaped-secret':
        '17339f3b99f06f426008e040b620933b53963f35d8a9ab65a273546e07c25d15',
  }.entries) {
    test('路径形状的键只生成 credentials 内摘要文件：${entry.key}', () async {
      final value = Uint8List.fromList([12, 0, 255]);
      await store.put(entry.key, value);
      expect(await store.get(entry.key), orderedEquals(value));
      final files = await root
          .list(recursive: true, followLinks: false)
          .toList();
      expect(files.whereType<File>().map((file) => file.uri), [
        record(entry.value).uri,
      ]);
      expect(await store.delete(entry.key), isTrue);
    });
  }

  for (final invalidKey in ['', 'invalid\u0000secret']) {
    test('空键或 NUL 键对所有操作均返回 invalidInput', () async {
      await expectLater(
        store.put(invalidKey, Uint8List.fromList([1])),
        throwsA(_error(CredentialError.invalidInput)),
      );
      await expectLater(
        store.get(invalidKey),
        throwsA(_error(CredentialError.invalidInput)),
      );
      await expectLater(
        store.delete(invalidKey),
        throwsA(_error(CredentialError.invalidInput)),
      );
      expect(cipher.calls, isEmpty);
      expect(await root.list().toList(), isEmpty);
    });
  }

  test('encrypt 平台错误为 unavailable，且不泄漏键、明文或平台详情', () async {
    const secret = 'plaintext-must-not-leak';
    cipher.encryptError = PlatformException(
      code: 'native-failure',
      message: '$_key $secret private-provider-details',
      details: secret,
    );
    await expectLater(
      store.put(_key, Uint8List.fromList(utf8.encode(secret))),
      throwsA(_error(CredentialError.unavailable, secrets: [secret])),
    );
    expect(await record().exists(), isFalse);
  });

  test('decrypt 认证错误为 unavailable，不误报 notFound 且不泄漏秘密', () async {
    const secret = 'plaintext-must-not-leak';
    await store.put(_key, Uint8List.fromList(utf8.encode(secret)));
    cipher.decryptError = PlatformException(
      code: 'authentication-failed',
      message: '$_key $secret private-provider-details',
      details: secret,
    );
    await expectLater(
      store.get(_key),
      throwsA(_error(CredentialError.unavailable, secrets: [secret])),
    );
    expect(await record().exists(), isTrue);
  });

  test('原生通道缺失映射 unavailable，不能回退明文存储', () async {
    messenger.setMockMethodCallHandler(_channel, null);
    await expectLater(
      store.put(_key, Uint8List.fromList([1, 2, 3])),
      throwsA(_error(CredentialError.unavailable)),
    );
    expect(await record().exists(), isFalse);
  });

  test('损坏 envelope 和原生 blob 均为 unavailable，不泄漏文件内容', () async {
    const secret = 'corrupt-file-secret-marker';
    await store.put(_key, Uint8List.fromList([1]));
    final valid = await record().readAsBytes();
    final corruptions = <List<int>>[
      [],
      [1],
      [2, ...valid.skip(1)],
      valid.take(32).toList(),
      [1, ..._hex(_digest)],
      [1, ..._hex(_digest), 2, ...cipher.blobs.single.skip(1)],
      [1, ..._hex(_digest), 1, 11, ...List<int>.filled(28, 0)],
      [1, ..._hex(_digest), 1, 12, ...List<int>.filled(27, 0)],
      utf8.encode(secret),
    ];
    for (final corrupt in corruptions) {
      await record().writeAsBytes(corrupt, flush: true);
      await expectLater(
        store.get(_key),
        throwsA(_error(CredentialError.unavailable, secrets: [secret])),
      );
    }
  });

  test('交换两个记录时身份不符，在调用 decrypt 前拒绝', () async {
    await store.put(_key, Uint8List.fromList([1]));
    await store.put(_otherKey, Uint8List.fromList([2]));
    final first = await record().readAsBytes();
    final second = await record(_otherDigest).readAsBytes();
    await record().writeAsBytes(second, flush: true);
    await record(_otherDigest).writeAsBytes(first, flush: true);
    cipher.calls.clear();
    await expectLater(
      store.get(_key),
      throwsA(_error(CredentialError.unavailable)),
    );
    await expectLater(
      store.get(_otherKey),
      throwsA(_error(CredentialError.unavailable)),
    );
    expect(cipher.calls, isEmpty);
  });

  test('覆盖加密失败时保留旧磁盘记录且旧值仍可读', () async {
    final old = Uint8List.fromList([0, 255, 42]);
    await store.put(_key, old);
    final before = await record().readAsBytes();
    cipher.encryptError = PlatformException(code: 'unavailable');
    await expectLater(
      store.put(_key, Uint8List.fromList([9, 8, 7])),
      throwsA(_error(CredentialError.unavailable)),
    );
    expect(await record().readAsBytes(), orderedEquals(before));
    expect(await store.get(_key), orderedEquals(old));
  });

  test('磁盘写入失败为 unavailable，恢复目录后旧记录保持完整', () async {
    final old = Uint8List.fromList([1, 0, 255]);
    await store.put(_key, old);
    final before = await record().readAsBytes();
    // 用普通文件阻塞目录，避免依赖 Windows/POSIX 不同的权限语义。
    final saved = await records().rename('${root.path}/saved-credentials');
    final blocker = File(records().path);
    await blocker.writeAsString('not-a-directory');
    try {
      await expectLater(
        store.put(_key, Uint8List.fromList([9])),
        throwsA(_error(CredentialError.unavailable)),
      );
      expect(
        await File('${saved.path}/$_digest.credential').readAsBytes(),
        orderedEquals(before),
      );
    } finally {
      await blocker.delete();
      await saved.rename(records().path);
    }
    expect(await store.get(_key), orderedEquals(old));
  });

  test('目录 provider 故障统一为 unavailable 且错误不含底层秘密', () async {
    final unavailable = AndroidCredentialStore(
      directoryProvider: () async => throw FileSystemException(
        'private-provider-details $_key',
        root.path,
      ),
      channel: _channel,
    );
    await expectLater(
      unavailable.put(_key, Uint8List.fromList([1])),
      throwsA(_error(CredentialError.unavailable)),
    );
    await expectLater(
      unavailable.get(_key),
      throwsA(_error(CredentialError.unavailable)),
    );
    await expectLater(
      unavailable.delete(_key),
      throwsA(_error(CredentialError.unavailable)),
    );
  });
}

Matcher _error(CredentialError code, {List<String> secrets = const []}) {
  return isA<CredentialException>()
      .having((error) => error.code, 'code', code)
      .having(
        (error) => error.toString(),
        'redacted message',
        allOf([
          for (final secret in [_key, 'private-provider-details', ...secrets])
            isNot(contains(secret)),
        ]),
      );
}

Uint8List _hex(String value) => Uint8List.fromList([
  for (var i = 0; i < value.length; i += 2)
    int.parse(value.substring(i, i + 2), radix: 16),
]);

bool _containsBytes(List<int> haystack, List<int> needle) {
  for (var offset = 0; offset <= haystack.length - needle.length; offset++) {
    var matches = true;
    for (var i = 0; i < needle.length; i++) {
      if (haystack[offset + i] != needle[i]) {
        matches = false;
        break;
      }
    }
    if (matches) return true;
  }
  return false;
}

// 仅模拟 Dart/native 协议；token 查表不是加密，也不验证 Android Keystore。
class _FakeCipher {
  final calls = <MethodCall>[];
  final blobs = <Uint8List>[];
  final _plaintext = <String, Uint8List>{};
  PlatformException? encryptError;
  PlatformException? decryptError;
  var _sequence = 0;

  Future<Object?> handle(MethodCall call) async {
    calls.add(call);
    final args = call.arguments as Map;
    expect(args.keys, unorderedEquals(['version', 'key', 'bytes']));
    expect(args['version'], 1);
    expect(args['key'], isA<Uint8List>());
    expect((args['key'] as Uint8List).length, 32);
    expect(args['bytes'], isA<Uint8List>());
    final bytes = args['bytes'] as Uint8List;
    switch (call.method) {
      case 'encrypt':
        if (encryptError != null) throw encryptError!;
        final token = ++_sequence;
        final blob = Uint8List(30);
        blob[0] = 1;
        blob[1] = 12;
        ByteData.sublistView(blob).setUint32(2, token);
        blob.fillRange(14, blob.length, 0xa5);
        blobs.add(Uint8List.fromList(blob));
        _plaintext[base64Encode(blob)] = Uint8List.fromList(bytes);
        return blob;
      case 'decrypt':
        if (decryptError != null) throw decryptError!;
        final plaintext = _plaintext[base64Encode(bytes)];
        if (plaintext == null) {
          throw PlatformException(code: 'authentication-failed');
        }
        return Uint8List.fromList(plaintext);
      default:
        throw MissingPluginException('Unexpected credential method');
    }
  }
}
