import 'dart:convert';

import 'package:material_ui/material_ui.dart';
import 'package:freelink/src/rust/api.dart' as rust_api;
import 'package:freelink/src/rust/frb_generated.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'FreeLink',
      theme: ThemeData(colorScheme: ColorScheme.fromSeed(seedColor: Colors.indigo)),
      home: const CorePage(),
    );
  }
}

class CorePage extends StatefulWidget {
  const CorePage({super.key});

  @override
  State<CorePage> createState() => _CorePageState();
}

class _CorePageState extends State<CorePage> {
  late Future<String> _snapshot;
  String? _version;
  bool _cancelled = false;

  @override
  void initState() {
    super.initState();
    _snapshot = _load();
  }

  Future<String> _load() async {
    _version = await rust_api.coreVersion();
    return rust_api.createSessionSnapshot(peerId: 'desktop-a');
  }

  Future<void> _cancel() async {
    await rust_api.cancelTaskPreview();
    if (mounted) setState(() => _cancelled = true);
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('FreeLink Core')),
      body: FutureBuilder<String>(
        future: _snapshot,
        builder: (context, snapshot) {
          if (!snapshot.hasData) return const Center(child: CircularProgressIndicator());
          final session = jsonDecode(snapshot.data!) as Map<String, dynamic>;
          return Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('版本 $_version'),
                Text(session['peer_id'] as String),
                Text(_cancelled ? '已取消' : '就绪'),
                const SizedBox(height: 16),
                FilledButton(onPressed: _cancel, child: const Text('取消演练任务')),
              ],
            ),
          );
        },
      ),
    );
  }
}
