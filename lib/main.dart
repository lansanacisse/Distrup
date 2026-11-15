import 'package:firebase_core/firebase_core.dart';
import 'package:flutter/material.dart';
import 'router.dart';
import 'constants/theme.dart';
import 'services/storage_service.dart';
import 'config.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  await StorageService.init();

  if (!FirebaseConfig.isConfigured) {
    throw StateError(
      'Missing FIREBASE_* values. '
      'Pass them with --dart-define at build time (see README).',
    );
  }

  await Firebase.initializeApp(options: FirebaseConfig.options);

  runApp(const FoodCampusApp());
}

class FoodCampusApp extends StatelessWidget {
  const FoodCampusApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp.router(
      title: 'foodCampus',
      debugShowCheckedModeBanner: false,
      theme: buildAppTheme(),
      routerConfig: createAppRouter(),
    );
  }
}
