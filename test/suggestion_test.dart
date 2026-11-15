import 'package:flutter_test/flutter_test.dart';
import 'package:foodcampus/models/suggestion.dart';

Suggestion make({
  String name = 'Restos du Campus',
  String city = 'Paris',
  String frequency = 'weekly',
  String? address,
  String? day,
  String? time,
  String? description,
}) =>
    Suggestion(
      name: name,
      city: city,
      frequency: frequency,
      address: address,
      day: day,
      time: time,
      description: description,
    );

void main() {
  test('normalise les espaces', () {
    final s = make(name: '  Restos   du\nCampus ', address: '   ');
    expect(s.name, 'Restos du Campus');
    expect(s.address, isNull);
  });

  test('valide une suggestion minimale', () {
    expect(make().isValid, isTrue);
  });

  test('refuse nom ou ville vides', () {
    expect(make(name: '   ').isValid, isFalse);
    expect(make(city: '').isValid, isFalse);
  });

  test('applique les limites reprises dans firestore.rules', () {
    expect(make(name: 'x' * Suggestion.maxName).isValid, isTrue);
    expect(make(name: 'x' * (Suggestion.maxName + 1)).isValid, isFalse);
    expect(make(city: 'x' * (Suggestion.maxCity + 1)).isValid, isFalse);
    expect(make(day: 'x' * (Suggestion.maxDay + 1)).isValid, isFalse);
    expect(make(time: 'x' * (Suggestion.maxTime + 1)).isValid, isFalse);
    expect(make(address: 'x' * (Suggestion.maxAddress + 1)).isValid, isFalse);
    expect(make(description: 'x' * (Suggestion.maxDescription + 1)).isValid,
        isFalse);
  });

  test('refuse une fréquence inconnue', () {
    expect(make(frequency: 'daily').isValid, isFalse);
  });

  test("toFirestore n'envoie que les champs remplis", () {
    expect(make(time: '18h', day: '').toFirestore(), {
      'name': 'Restos du Campus',
      'city': 'Paris',
      'frequency': 'weekly',
      'time': '18h',
    });
  });
}
