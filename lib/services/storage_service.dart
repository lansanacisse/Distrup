import 'dart:convert';
import 'dart:math';
import 'package:shared_preferences/shared_preferences.dart';

// SharedPreferences is initialized once at startup so reads can stay synchronous.
class StorageService {
  static const _cityKey = 'foodCampus_city';
  static const _favoritesKey = 'foodCampus_favorites';
  static const _onboardingKey = 'foodCampus_onboarding';
  static const _lastSuggestionAtKey = 'foodCampus_last_suggestion_at';
  static const _clientFingerprintKey = 'foodCampus_client_fingerprint';

  static late SharedPreferences _prefs;

  static Future<void> init() async {
    _prefs = await SharedPreferences.getInstance();
  }

  static bool hasSeenOnboarding() => _prefs.getBool(_onboardingKey) ?? false;

  static Future<void> markOnboardingSeen() =>
      _prefs.setBool(_onboardingKey, true);

  static Map<String, String>? getSavedCity() {
    final raw = _prefs.getString(_cityKey);
    if (raw == null) return null;
    return Map<String, String>.from(jsonDecode(raw) as Map);
  }

  static Future<void> saveCity(Map<String, String> city) =>
      _prefs.setString(_cityKey, jsonEncode(city));

  static Future<void> clearCity() => _prefs.remove(_cityKey);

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

  static DateTime? getLastSuggestionAt() {
    final raw = _prefs.getString(_lastSuggestionAtKey);
    if (raw == null) return null;
    return DateTime.tryParse(raw);
  }

  static Future<void> setLastSuggestionAt(DateTime value) =>
      _prefs.setString(_lastSuggestionAtKey, value.toIso8601String());

  static String getClientFingerprint() {
    final existing = _prefs.getString(_clientFingerprintKey);
    if (existing != null && existing.isNotEmpty) {
      return existing;
    }

    final bytes = List<int>.generate(16, (_) => Random.secure().nextInt(256));
    final value = base64UrlEncode(bytes).replaceAll('=', '');
    _prefs.setString(_clientFingerprintKey, value);
    return value;
  }
}
