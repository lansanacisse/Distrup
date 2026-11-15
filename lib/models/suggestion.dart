/// Suggestion d'association envoyée depuis l'écran « Suggérer ».
///
/// Firestore : `suggestions/{id}`. Les limites ci-dessous sont reprises à
/// l'identique dans `firestore.rules` : toute modification doit être faite
/// des deux côtés (les tests des règles le vérifient).
class Suggestion {
  static const maxName = 200;
  static const maxCity = 120;
  static const maxAddress = 200;
  static const maxDay = 60;
  static const maxTime = 60;
  static const maxDescription = 800;
  static const frequencies = ['weekly', 'monthly'];

  /// Délai minimal entre deux envois (imposé par les règles via rate_limits).
  static const minInterval = Duration(minutes: 2);

  final String name;
  final String city;
  final String frequency;
  final String? address;
  final String? day;
  final String? time;
  final String? description;

  Suggestion({
    required String name,
    required String city,
    required this.frequency,
    String? address,
    String? day,
    String? time,
    String? description,
  })  : name = normalize(name),
        city = normalize(city),
        address = _optional(address),
        day = _optional(day),
        time = _optional(time),
        description = _optional(description);

  /// Supprime les espaces superflus (début, fin, répétitions).
  static String normalize(String value) =>
      value.trim().replaceAll(RegExp(r'\s+'), ' ');

  static String? _optional(String? value) {
    if (value == null) return null;
    final n = normalize(value);
    return n.isEmpty ? null : n;
  }

  static bool _within(String? value, int max) =>
      value == null || value.length <= max;

  bool get hasValidName => name.isNotEmpty && name.length <= maxName;
  bool get hasValidCity => city.isNotEmpty && city.length <= maxCity;

  bool get hasValidOptionalFields =>
      _within(address, maxAddress) &&
      _within(day, maxDay) &&
      _within(time, maxTime) &&
      _within(description, maxDescription);

  bool get isValid =>
      hasValidName &&
      hasValidCity &&
      frequencies.contains(frequency) &&
      hasValidOptionalFields;

  /// Champs saisis par l'utilisateur, sans les valeurs vides. `uid`, `status`
  /// et `submitted_at` sont ajoutés par DataService.
  Map<String, String> toFirestore() => {
        'name': name,
        'city': city,
        'frequency': frequency,
        if (address != null) 'address': address!,
        if (day != null) 'day': day!,
        if (time != null) 'time': time!,
        if (description != null) 'description': description!,
      };
}
