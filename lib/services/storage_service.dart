import 'dart:convert';
import 'package:shared_preferences/shared_preferences.dart';

class StorageService {
  static const _cityKey         = 'foodcampus_city';
  static const _favoritesKey    = 'foodcampus_favorites';
  static const _onboardingKey   = 'foodcampus_onboarding';

  // ─── Onboarding ────────────────────────────────────────────────────────────

  static Future<bool> hasSeenOnboarding() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getBool(_onboardingKey) ?? false;
  }

  static Future<void> markOnboardingSeen() async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setBool(_onboardingKey, true);
  }

  // ─── Ville ─────────────────────────────────────────────────────────────────

  static Future<Map<String, String>?> getSavedCity() async {
    final prefs = await SharedPreferences.getInstance();
    final raw = prefs.getString(_cityKey);
    if (raw == null) return null;
    return Map<String, String>.from(jsonDecode(raw) as Map);
  }

  static Future<void> saveCity(Map<String, String> city) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_cityKey, jsonEncode(city));
  }

  static Future<void> clearCity() async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.remove(_cityKey);
  }

  // ─── Favoris ───────────────────────────────────────────────────────────────

  static Future<List<String>> getFavorites() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getStringList(_favoritesKey) ?? [];
  }

  static Future<void> addFavorite(String id) async {
    final current = await getFavorites();
    if (!current.contains(id)) {
      final prefs = await SharedPreferences.getInstance();
      await prefs.setStringList(_favoritesKey, [...current, id]);
    }
  }

  static Future<void> removeFavorite(String id) async {
    final current = await getFavorites();
    final prefs = await SharedPreferences.getInstance();
    await prefs.setStringList(_favoritesKey, current.where((f) => f != id).toList());
  }

  static Future<bool> isFavorite(String id) async {
    final current = await getFavorites();
    return current.contains(id);
  }
}
