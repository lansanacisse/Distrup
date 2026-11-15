import 'package:flutter_test/flutter_test.dart';
import 'package:foodcampus/services/storage_service.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  setUp(() async {
    SharedPreferences.setMockInitialValues({});
    await StorageService.init();
  });

  test('onboarding non vu par défaut puis marqué', () async {
    expect(StorageService.hasSeenOnboarding(), isFalse);
    await StorageService.markOnboardingSeen();
    expect(StorageService.hasSeenOnboarding(), isTrue);
  });

  test('ville : sauvegarde, lecture, suppression', () async {
    expect(StorageService.getSavedCity(), isNull);
    await StorageService.saveCity({'name': 'Lyon', 'slug': 'lyon'});
    expect(StorageService.getSavedCity(), {'name': 'Lyon', 'slug': 'lyon'});
    await StorageService.clearCity();
    expect(StorageService.getSavedCity(), isNull);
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

  test("l'empreinte client est stable et de taille acceptée par la RPC", () {
    final first = StorageService.getClientFingerprint();
    final second = StorageService.getClientFingerprint();

    expect(first, isNotEmpty);
    expect(first.length, lessThanOrEqualTo(128));
    expect(first.contains('='), isFalse);
    expect(second, first);
  });
}
