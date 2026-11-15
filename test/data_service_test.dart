import 'package:flutter_test/flutter_test.dart';
import 'package:foodcampus/services/data_service.dart';

void main() {
  group('DataService.suggestionPayload', () {
    test('garde les champs autorisés non vides', () {
      final payload = DataService.suggestionPayload({
        'name': 'Asso',
        'city': 'Paris',
        'frequency': 'weekly',
        'address': null,
        'day': '',
        'time': '18h',
      });

      expect(payload, {
        'name': 'Asso',
        'city': 'Paris',
        'frequency': 'weekly',
        'time': '18h',
      });
    });

    test('ignore les champs inconnus (refusés par les règles Firestore)', () {
      final payload = DataService.suggestionPayload({
        'name': 'Asso',
        'city': 'Paris',
        'frequency': 'monthly',
        'status': 'approved',
        'uid': 'pirate',
      });

      expect(payload.keys, unorderedEquals(['name', 'city', 'frequency']));
    });
  });
}
