import 'package:flutter_test/flutter_test.dart';
import 'package:freelink/main.dart';
import 'package:freelink/src/rust/api.dart' as rust_api;
import 'package:freelink/src/rust/frb_generated.dart';

class _FakeRustApi extends RustLibApi {
  @override
  Future<String> crateApiCoreVersion() async => '0.1.0';

  @override
  Future<void> crateApiInitApp() async {}

  @override
  Future<String> crateApiCreateSessionSnapshot({required String peerId}) async =>
      '{"id":"session-1","peer_id":"$peerId","state":"ready","tasks":[]}';

  @override
  Future<bool> crateApiCancelTaskPreview() async => true;
}

void main() {
  testWidgets('Flutter can call Rust core DTO APIs through FRB', (WidgetTester tester) async {
    RustLib.initMock(api: _FakeRustApi());
    final version = await rust_api.coreVersion();
    final snapshot = await rust_api.createSessionSnapshot(peerId: 'desktop-a');
    final cancelled = await rust_api.cancelTaskPreview();

    expect(version, '0.1.0');
    expect(snapshot, contains('desktop-a'));
    expect(cancelled, isTrue);

    await tester.pumpWidget(const MyApp());
    expect(find.text('Flutter Demo Home Page'), findsOneWidget);
  });
}
