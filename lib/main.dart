import 'package:flutter/material.dart';
import 'package:supabase_flutter/supabase_flutter.dart';
import 'router.dart';
import 'constants/theme.dart';
import 'services/storage_service.dart';
import 'config.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  await StorageService.init();

  await Supabase.initialize(
    url:     SupabaseConfig.url,
    anonKey: SupabaseConfig.anonKey,
  );

  runApp(const FoodCampusApp());
}

class FoodCampusApp extends StatelessWidget {
  const FoodCampusApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp.router(
      title:                  'foodCampus',
      debugShowCheckedModeBanner: false,
      theme:                  buildAppTheme(),
      routerConfig:           createAppRouter(),
    );
  }
}
