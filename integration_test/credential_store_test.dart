import 'dart:convert';
import 'dart:io';

import 'package:crypto/crypto.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:freelink/credentials/android_credential_store.dart';
import 'package:integration_test/integration_test.dart';
import 'package:path_provider/path_provider.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  const phase = String.fromEnvironment(
    'CREDENTIAL_TEST_PHASE',
    defaultValue: 'crud',
  );
  const restartKey = 'integration-credential-process-restart';
  final restartValue = Uint8List.fromList(
    List.generate(64, (i) => i * 3 % 256),
  );

  testWidgets('真实 Android Keystore 凭据存储：$phase', (tester) async {
    expect(Platform.isAndroid, isTrue);
    final store = AndroidCredentialStore();
    if (phase == 'write') {
      await store.put(restartKey, restartValue);
      expect(await store.get(restartKey), orderedEquals(restartValue));
      await _expectSecureEnvelope(restartKey, restartValue);
      return;
    }
    if (phase == 'read') {
      try {
        expect(await store.get(restartKey), orderedEquals(restartValue));
        await _expectSecureEnvelope(restartKey, restartValue);
      } finally {
        await store.delete(restartKey);
      }
      return;
    }
    final key = 'integration-${DateTime.now().microsecondsSinceEpoch}';
    addTearDown(() async => store.delete(key));
    final value = Uint8List.fromList(
      List.generate(96, (i) => (i * 17 + 91) % 256),
    );
    await expectLater(
      store.get(key),
      throwsA(
        isA<CredentialException>().having(
          (e) => e.code,
          'code',
          CredentialError.notFound,
        ),
      ),
    );
    await store.put(key, value);
    expect(await store.get(key), orderedEquals(value));
    await _expectSecureEnvelope(key, value);
    final replacement = Uint8List.fromList([0, 255, 17]);
    await store.put(key, replacement);
    expect(await AndroidCredentialStore().get(key), orderedEquals(replacement));
    expect(await store.delete(key), isTrue);
    expect(await store.delete(key), isFalse);
  });
}

Future<void> _expectSecureEnvelope(String key, Uint8List value) async {
  final root = await getApplicationSupportDirectory();
  final digest = sha256.convert(utf8.encode(key));
  final record = File('${root.path}/credentials/$digest.credential');
  final blob = await record.readAsBytes();
  expect(blob[0], 1);
  expect(blob.sublist(1, 33), orderedEquals(digest.bytes));
  expect(blob[33], 1);
  expect(blob[34], 12);
  final diskValues = <String>[];
  for (final entity
      in await root.list(recursive: true, followLinks: false).toList()) {
    if (entity is File) {
      diskValues.add(base64Encode(await entity.readAsBytes()));
    }
  }
  expect(diskValues, isNot(contains(base64Encode(value))));
}
