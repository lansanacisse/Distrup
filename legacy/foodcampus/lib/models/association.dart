/// Distribution alimentaire affichée dans l'application.
///
/// Firestore : `associations/{id}` (schéma complet dans firebase/schema.md).
/// Les documents sont saisis à la main dans la console : la lecture est
/// tolérante (un champ du mauvais type est ignoré au lieu de tout casser).
class Association {
  static const frequencies = ['weekly', 'monthly'];

  final String id;
  final String name;
  final String? citySlug;
  final String? cityName;
  final String? description;
  final String? address;
  final String? zipCode;
  final double? latitude;
  final double? longitude;
  final String? frequency;
  final String? dayOfWeek;
  final String? time;
  final String? schedule;
  final String? image;
  final String? website;
  final List<String> products;
  final bool isVerified;

  const Association({
    required this.id,
    required this.name,
    this.citySlug,
    this.cityName,
    this.description,
    this.address,
    this.zipCode,
    this.latitude,
    this.longitude,
    this.frequency,
    this.dayOfWeek,
    this.time,
    this.schedule,
    this.image,
    this.website,
    this.products = const [],
    this.isVerified = false,
  });

  /// Construit une association depuis un document Firestore, ou renvoie null
  /// si le document n'a pas de nom exploitable.
  static Association? tryFromFirestore(String id, Map<String, dynamic> data) {
    final name = _str(data['name']);
    if (name == null) return null;
    return Association(
      id:          id,
      name:        name,
      citySlug:    _str(data['city_slug']),
      cityName:    _str(data['city_name']),
      description: _str(data['description']),
      address:     _str(data['address']),
      zipCode:     _str(data['zip_code']) ?? _numAsString(data['zip_code']),
      latitude:    _double(data['latitude']),
      longitude:   _double(data['longitude']),
      frequency:   _str(data['frequency']),
      dayOfWeek:   _str(data['day_of_week']),
      time:        _str(data['time']),
      schedule:    _str(data['schedule']),
      image:       _str(data['image']),
      website:     _str(data['website']),
      products:    (data['products'] is List)
          ? (data['products'] as List).whereType<String>().toList()
          : const [],
      isVerified:  data['is_verified'] == true,
    );
  }

  static String? _str(Object? v) {
    if (v is! String) return null;
    final t = v.trim();
    return t.isEmpty ? null : t;
  }

  static String? _numAsString(Object? v) => v is int ? v.toString() : null;

  static double? _double(Object? v) => v is num ? v.toDouble() : null;

  String get freqLabel {
    const labels = {
      'weekly':  'Par semaine',
      'monthly': 'Par mois',
    };
    return labels[frequency] ?? frequency ?? '';
  }

  String get scheduleDisplay {
    final parts = <String>[];
    if (dayOfWeek != null) parts.add(dayOfWeek!);
    if (time != null) parts.add(time!);
    if (schedule != null && parts.isEmpty) parts.add(schedule!);
    return parts.join(' · ');
  }
}
