import 'dart:convert';
import 'package:shared_preferences/shared_preferences.dart';
import '../models/city.dart';

/// Préférences locales (jamais envoyées au serveur).
/// Initialisé une fois au démarrage pour que les lectures restent synchrones.
class StorageService {
  static const _cityKey = 'foodCampus_city';
  static const _favoritesKey = 'foodCampus_favorites';
  static const _onboardingKey = 'foodCampus_onboarding';
  static const _lastSuggestionAtKey = 'foodCampus_last_suggestion_at';

  /// Clés des anciennes versions (Supabase), supprimées au démarrage.
  static const _legacyKeys = ['foodCampus_client_fingerprint'];

  static late SharedPreferences _prefs;

  static Future<void> init() async {
    _prefs = await SharedPreferences.getInstance();
    for (final key in _legacyKeys) {
      if (_prefs.containsKey(key)) await _prefs.remove(key);
    }
  }

  static bool hasSeenOnboarding() => _prefs.getBool(_onboardingKey) ?? false;

  static Future<void> markOnboardingSeen() =>
      _prefs.setBool(_onboardingKey, true);

  /// Ville choisie, ou null si absente ou illisible.
  static City? getSavedCity() {
    final raw = _prefs.getString(_cityKey);
    if (raw == null) return null;
    try {
      return City.tryFromJson(jsonDecode(raw));
    } on FormatException {
      return null;
    }
  }

  static Future<void> saveCity(City city) =>
      _prefs.setString(_cityKey, jsonEncode(city.toJson()));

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
}
