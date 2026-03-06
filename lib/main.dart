import 'package:flutter/material.dart';
import 'package:supabase_flutter/supabase_flutter.dart';
import 'router.dart';
import 'constants/theme.dart';

// ─────────────────────────────────────────────────────────────────────────────
// Remplacez ces valeurs par celles de votre projet Supabase
// Tableau de bord → Settings → API
// ─────────────────────────────────────────────────────────────────────────────
const _supabaseUrl    = 'https://qjvagpzxpzayddkeadxx.supabase.co';
const _supabaseAnonKey = 'sb_publishable_Nav8IfiXrgFcCaKBswem6A_UC_EcX3N';
// ─────────────────────────────────────────────────────────────────────────────

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  await Supabase.initialize(
    url: _supabaseUrl,
    anonKey: _supabaseAnonKey,
  );

  runApp(const FoodCampusApp());
}

class FoodCampusApp extends StatelessWidget {
  const FoodCampusApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp.router(
      title: 'FoodCampus',
      debugShowCheckedModeBanner: false,
      theme: buildAppTheme(),
      routerConfig: appRouter,
    );
  }
}
