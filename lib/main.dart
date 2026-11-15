import 'package:firebase_app_check/firebase_app_check.dart';
import 'package:firebase_core/firebase_core.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'router.dart';
import 'constants/theme.dart';
import 'services/storage_service.dart';
import 'config.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  await StorageService.init();

  if (!FirebaseConfig.isConfigured) {
    // Build lancé sans les --dart-define Firebase : message explicite
    // plutôt qu'un écran noir.
    runApp(const _ConfigErrorApp());
    return;
  }

  await Firebase.initializeApp(options: FirebaseConfig.options);

  // App Check : seules les vraies installations de l'app (Play Integrity)
  // obtiennent un jeton. L'application stricte se règle dans la console
  // Firebase (App Check > Firestore / Authentication > Appliquer).
  await FirebaseAppCheck.instance.activate(
    providerAndroid: kDebugMode
        ? const AndroidDebugProvider()
        : const AndroidPlayIntegrityProvider(),
  );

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

class _ConfigErrorApp extends StatelessWidget {
  const _ConfigErrorApp();

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      debugShowCheckedModeBanner: false,
      theme: buildAppTheme(),
      home: const Scaffold(
        body: Center(
          child: Padding(
            padding: EdgeInsets.all(32),
            child: Text(
              'Configuration Firebase manquante.\n\n'
              'Lancez l\'application avec les --dart-define FIREBASE_* '
              '(voir README).',
              textAlign: TextAlign.center,
            ),
          ),
        ),
      ),
    );
  }
}
