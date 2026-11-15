import 'package:flutter_test/flutter_test.dart';
import 'package:foodcampus/models/association.dart';

void main() {
  group('Association.fromJson', () {
    test('lit une ligne Supabase complète avec la ville jointe', () {
      final a = Association.fromJson({
        'id': 'a1',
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
        'cities': {'name': 'Paris'},
      });

      expect(a.id, 'a1');
      expect(a.zipCode, '75005');
      expect(a.latitude, 48.0);
      expect(a.products, ['Fruits', 'Pâtes']);
      expect(a.isVerified, isTrue);
      expect(a.cityName, 'Paris');
    });

    test('applique les valeurs par défaut quand les champs manquent', () {
      final a = Association.fromJson({'id': 'a2', 'name': 'Minimal'});

      expect(a.products, isEmpty);
      expect(a.isVerified, isFalse);
      expect(a.cityName, isNull);
      expect(a.latitude, isNull);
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
