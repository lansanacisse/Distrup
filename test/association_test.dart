import 'package:flutter_test/flutter_test.dart';
import 'package:foodcampus/models/association.dart';

void main() {
  group('Association.tryFromFirestore', () {
    test('lit un document Firestore complet', () {
      final a = Association.tryFromFirestore('a1', {
        'name': 'Restos du Campus',
        'description': 'Paniers gratuits',
        'address': '1 rue X',
        'zip_code': '75005',
        'latitude': 48,
        'longitude': 2.35,
        'frequency': 'weekly',
        'day_of_week': 'Mardi',
        'time': '18h',
        'website': 'https://example.org',
        'products': ['Fruits', 42, 'Pâtes'],
        'is_verified': true,
        'city_slug': 'paris',
        'city_name': 'Paris',
      })!;

      expect(a.id, 'a1');
      expect(a.citySlug, 'paris');
      expect(a.cityName, 'Paris');
      expect(a.zipCode, '75005');
      expect(a.latitude, 48.0);
      expect(a.products, ['Fruits', 'Pâtes']);
      expect(a.isVerified, isTrue);
    });

    test('applique les valeurs par défaut quand les champs manquent', () {
      final a = Association.tryFromFirestore('a2', {'name': 'Minimal'})!;

      expect(a.products, isEmpty);
      expect(a.isVerified, isFalse);
      expect(a.cityName, isNull);
      expect(a.latitude, isNull);
    });

    test('ignore un document sans nom exploitable', () {
      expect(Association.tryFromFirestore('x', {'is_verified': true}), isNull);
      expect(Association.tryFromFirestore('x', {'name': '   '}), isNull);
      expect(Association.tryFromFirestore('x', {'name': 42}), isNull);
    });

    test('ignore les champs du mauvais type (saisie console) sans planter', () {
      final a = Association.tryFromFirestore('x', {
        'name': 'Asso',
        'latitude': '48.8',
        'products': 'Fruits',
        'is_verified': 'true',
        'zip_code': 75005,
        'website': 123,
      })!;

      expect(a.latitude, isNull);
      expect(a.products, isEmpty);
      expect(a.isVerified, isFalse);
      expect(a.zipCode, '75005');
      expect(a.website, isNull);
    });
  });

  group('Association.freqLabel', () {
    Association withFreq(String? f) =>
        Association(id: 'x', name: 'x', frequency: f);

    test('traduit les fréquences connues', () {
      expect(withFreq('weekly').freqLabel, 'Par semaine');
      expect(withFreq('monthly').freqLabel, 'Par mois');
    });

    test('renvoie la valeur brute ou vide sinon', () {
      expect(withFreq('daily').freqLabel, 'daily');
      expect(withFreq(null).freqLabel, '');
    });
  });

  group('Association.scheduleDisplay', () {
    test('combine jour et heure', () {
      const a = Association(id: 'x', name: 'x', dayOfWeek: 'Mardi', time: '18h');
      expect(a.scheduleDisplay, 'Mardi · 18h');
    });

    test('utilise schedule seulement sans jour ni heure', () {
      const a = Association(id: 'x', name: 'x', schedule: '1er lundi du mois');
      expect(a.scheduleDisplay, '1er lundi du mois');

      const b = Association(
          id: 'x', name: 'x', dayOfWeek: 'Lundi', schedule: 'ignoré');
      expect(b.scheduleDisplay, 'Lundi');
    });

    test('vide sans aucune information', () {
      const a = Association(id: 'x', name: 'x');
      expect(a.scheduleDisplay, '');
    });
  });
}
