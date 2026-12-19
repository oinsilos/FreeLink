import 'package:flutter_test/flutter_test.dart';
import 'package:freelink/main.dart';
import 'package:freelink/src/rust/frb_generated.dart';

class _PageRustApi extends RustLibApi {
  bool cancelled = false;

  @override
  Future<String> crateApiCoreVersion() async => '0.1.0';

  @override
  Future<void> crateApiInitApp() async {}

  @override
  Future<String> crateApiCreateSessionSnapshot({required String peerId}) async =>
      '{"id":"session-1","peer_id":"$peerId","state":"ready","tasks":[]}';

  @override
  Future<bool> crateApiCancelTaskPreview() async {
    cancelled = true;
    return true;
  }
}

void main() {
  testWidgets('core page displays Rust state and cancels preview task', (tester) async {
    final api = _PageRustApi();
    RustLib.initMock(api: api);
    await tester.pumpWidget(const MyApp());
    await tester.pumpAndSettle();

    expect(find.text('FreeLink Core'), findsOneWidget);
    expect(find.text('版本 0.1.0'), findsOneWidget);
    expect(find.text('desktop-a'), findsOneWidget);
    expect(find.text('就绪'), findsOneWidget);

    await tester.tap(find.text('取消演练任务'));
    await tester.pumpAndSettle();
    expect(api.cancelled, isTrue);
    expect(find.text('已取消'), findsOneWidget);
  });
}
