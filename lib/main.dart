import 'package:flutter/material.dart';
import 'package:supabase_flutter/supabase_flutter.dart';
import 'router.dart';
import 'constants/theme.dart';
import 'services/storage_service.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  // Q-06 : SharedPreferences initialisé une seule fois au démarrage
  await StorageService.init();

  // S-01 : clés injectées via --dart-define, jamais dans le bundle
  const supabaseUrl     = String.fromEnvironment('SUPABASE_URL');
  const supabaseAnonKey = String.fromEnvironment('SUPABASE_ANON_KEY');

  assert(supabaseUrl.isNotEmpty,     'SUPABASE_URL manquant — lance via run_dev.sh');
  assert(supabaseAnonKey.isNotEmpty, 'SUPABASE_ANON_KEY manquant — lance via run_dev.sh');

  await Supabase.initialize(url: supabaseUrl, anonKey: supabaseAnonKey);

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
      // Q-04 : factory function plutôt que variable globale
      routerConfig: createAppRouter(),
    );
  }
}