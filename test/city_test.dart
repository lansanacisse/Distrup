import 'package:flutter_test/flutter_test.dart';
import 'package:foodcampus/constants/cities.dart';
import 'package:foodcampus/models/city.dart';

void main() {
  test("fromFirestore utilise l'id du document en secours", () {
    expect(City.fromFirestore('lyon', {}), const City(name: 'lyon', slug: 'lyon'));
    expect(City.fromFirestore('lyon', {'name': 'Lyon', 'slug': 'lyon'}).name, 'Lyon');
  });

  test('tryFromJson rejette les données invalides', () {
    expect(City.tryFromJson({'name': 'Lyon', 'slug': 'lyon'}),
        const City(name: 'Lyon', slug: 'lyon'));
    expect(City.tryFromJson({'name': 'Lyon'}), isNull);
    expect(City.tryFromJson({'name': 1, 'slug': 'x'}), isNull);
    expect(City.tryFromJson('Lyon'), isNull);
    expect(City.tryFromJson(null), isNull);
  });

  test('la liste de secours a des slugs uniques au format attendu', () {
    final slugs = kFallbackCities.map((c) => c.slug).toList();
    expect(slugs.toSet().length, slugs.length);
    for (final s in slugs) {
      expect(RegExp(r'^[a-z0-9]+(-[a-z0-9]+)*$').hasMatch(s), isTrue, reason: s);
    }
  });
}
