import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'screens/onboarding_screen.dart';
import 'screens/home_screen.dart';
import 'screens/favorites_screen.dart';
import 'screens/suggest_screen.dart';
import 'screens/donations_screen.dart';
import 'screens/association_detail_screen.dart';
import 'widgets/main_scaffold.dart';

final appRouter = GoRouter(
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
        GoRoute(path: '/donations', builder: (_, __) => const DonationsScreen()),
        GoRoute(path: '/favorites', builder: (_, __) => const FavoritesScreen()),
        GoRoute(path: '/suggest',   builder: (_, __) => const SuggestScreen()),
      ],
    ),
    GoRoute(
      path: '/association/:id',
      builder: (_, state) =>
          AssociationDetailScreen(id: state.pathParameters['id']!),
    ),
  ],
);
