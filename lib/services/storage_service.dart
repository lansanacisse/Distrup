import 'dart:convert';
import 'package:shared_preferences/shared_preferences.dart';

// Q-06 : SharedPreferences initialisé une seule fois via StorageService.init()
// appelé dans main() — les méthodes de lecture deviennent synchrones.
class StorageService {
  static const _cityKey       = 'foodCampus_city';
  static const _favoritesKey  = 'foodCampus_favorites';
  static const _onboardingKey = 'foodCampus_onboarding';

  static late SharedPreferences _prefs;

  static Future<void> init() async {
    _prefs = await SharedPreferences.getInstance();
  }

  // ─── Onboarding ────────────────────────────────────────────────────────────

  static bool hasSeenOnboarding() =>
      _prefs.getBool(_onboardingKey) ?? false;

  static Future<void> markOnboardingSeen() =>
      _prefs.setBool(_onboardingKey, true);

  // ─── Ville ─────────────────────────────────────────────────────────────────

  static Map<String, String>? getSavedCity() {
    final raw = _prefs.getString(_cityKey);
    if (raw == null) return null;
    return Map<String, String>.from(jsonDecode(raw) as Map);
  }

  static Future<void> saveCity(Map<String, String> city) =>
      _prefs.setString(_cityKey, jsonEncode(city));

  static Future<void> clearCity() => _prefs.remove(_cityKey);

  // ─── Favoris ───────────────────────────────────────────────────────────────

  static List<String> getFavorites() =>
      _prefs.getStringList(_favoritesKey) ?? [];

  static Future<void> addFavorite(String id) {
    final current = getFavorites();
    if (current.contains(id)) return Future.value();
    return _prefs.setStringList(_favoritesKey, [...current, id]);
  }

  static Future<void> removeFavorite(String id) {
    final current = getFavorites();
    return _prefs.setStringList(
        _favoritesKey, current.where((f) => f != id).toList());
  }

  static bool isFavorite(String id) => getFavorites().contains(id);
}