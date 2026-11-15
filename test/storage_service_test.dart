import 'package:flutter_test/flutter_test.dart';
import 'package:foodcampus/models/city.dart';
import 'package:foodcampus/services/storage_service.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  Future<void> initWith(Map<String, Object> values) async {
    SharedPreferences.setMockInitialValues(values);
    await StorageService.init();
  }

  setUp(() => initWith({}));

  test('onboarding non vu par défaut puis marqué', () async {
    expect(StorageService.hasSeenOnboarding(), isFalse);
    await StorageService.markOnboardingSeen();
    expect(StorageService.hasSeenOnboarding(), isTrue);
  });

  test('ville : sauvegarde, lecture, suppression', () async {
    const lyon = City(name: 'Lyon', slug: 'lyon');
    expect(StorageService.getSavedCity(), isNull);
    await StorageService.saveCity(lyon);
    expect(StorageService.getSavedCity(), lyon);
    await StorageService.clearCity();
    expect(StorageService.getSavedCity(), isNull);
  });

  test('ville corrompue : renvoie null au lieu de planter', () async {
    await initWith({'foodCampus_city': '{pas du json'});
    expect(StorageService.getSavedCity(), isNull);

    await initWith({'foodCampus_city': '{"name":"Lyon"}'});
    expect(StorageService.getSavedCity(), isNull);
  });

  test("supprime l'ancienne empreinte client (version Supabase)", () async {
    await initWith({'foodCampus_client_fingerprint': 'abc'});
    final prefs = await SharedPreferences.getInstance();
    expect(prefs.containsKey('foodCampus_client_fingerprint'), isFalse);
  });

  test('favoris : ajout sans doublon puis retrait', () async {
    await StorageService.addFavorite('a1');
    await StorageService.addFavorite('a1');
    await StorageService.addFavorite('a2');
    expect(StorageService.getFavorites(), ['a1', 'a2']);
    expect(StorageService.isFavorite('a1'), isTrue);

    await StorageService.removeFavorite('a1');
    expect(StorageService.getFavorites(), ['a2']);
    expect(StorageService.isFavorite('a1'), isFalse);
  });

  test('date de dernière suggestion persistée', () async {
    expect(StorageService.getLastSuggestionAt(), isNull);
    final now = DateTime.utc(2026, 11, 15, 12);
    await StorageService.setLastSuggestionAt(now);
    expect(StorageService.getLastSuggestionAt(), now);
  });
}
