import 'package:flutter_test/flutter_test.dart';
import 'package:freelink/src/rust/api.dart';
import 'package:freelink/src/rust/frb_generated.dart';

void main() {
  setUpAll(() async {
    await RustLib.init();
  });

  tearDownAll(() {
    RustLib.dispose();
  });

  test('通过真实 Rust 桥接返回核心版本', () async {
    expect(await coreVersion(), '0.1.0');
  });
}
