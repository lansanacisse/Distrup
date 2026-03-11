import 'package:go_router/go_router.dart';
import 'screens/onboarding_screen.dart';
import 'screens/home_screen.dart';
import 'screens/favorites_screen.dart';
import 'screens/suggest_screen.dart';
import 'screens/reglages/reglages_screen.dart';
import 'screens/association_detail_screen.dart';
import 'widgets/main_scaffold.dart';

// Q-04 : factory function plutôt que variable globale top-level
// → permet la réinitialisation et simplifie les tests
GoRouter createAppRouter() => GoRouter(
  initialLocation: '/',
  routes: [
    GoRoute(
      path: '/',
      builder: (_, __) => const OnboardingScreen(),
    ),
    ShellRoute(
      builder: (_, state, child) => MainScaffold(child: child),
      routes: [
        GoRoute(path: '/home',      builder: (_, __) => const HomeScreen()),
        GoRoute(path: '/favorites', builder: (_, __) => const FavoritesScreen()),
        GoRoute(path: '/suggest',   builder: (_, __) => const SuggestScreen()),
        GoRoute(path: '/reglages',  builder: (_, __) => const ReglagesScreen()),
      ],
    ),
    GoRoute(
      path: '/association/:id',
      builder: (_, state) =>
          AssociationDetailScreen(id: state.pathParameters['id']!),
    ),
  ],
); 