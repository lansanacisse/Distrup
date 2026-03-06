class Association {
  final String id;
  final String name;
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
  final List<String> products;
  final String? requirements;
  final int? capacity;
  final String? registrationUrl;
  final String? contact;
  final String? email;
  final String? phone;
  final bool isVerified;
  final String? cityName;

  const Association({
    required this.id,
    required this.name,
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
    this.products = const [],
    this.requirements,
    this.capacity,
    this.registrationUrl,
    this.contact,
    this.email,
    this.phone,
    this.isVerified = false,
    this.cityName,
  });

  factory Association.fromJson(Map<String, dynamic> json) {
    return Association(
      id:              json['id'] as String,
      name:            json['name'] as String,
      description:     json['description'] as String?,
      address:         json['address'] as String?,
      zipCode:         json['zip_code'] as String?,
      latitude:        (json['latitude'] as num?)?.toDouble(),
      longitude:       (json['longitude'] as num?)?.toDouble(),
      frequency:       json['frequency'] as String?,
      dayOfWeek:       json['day_of_week'] as String?,
      time:            json['time'] as String?,
      schedule:        json['schedule'] as String?,
      image:           json['image'] as String?,
      products:        json['products'] != null
          ? List<String>.from(json['products'] as List)
          : [],
      requirements:    json['requirements'] as String?,
      capacity:        json['capacity'] as int?,
      registrationUrl: json['registration_url'] as String?,
      contact:         json['contact'] as String?,
      email:           json['email'] as String?,
      phone:           json['phone'] as String?,
      isVerified:      (json['is_verified'] as bool?) ?? false,
      cityName:        json['cities']?['name'] as String?,
    );
  }

  String get freqLabel {
    const labels = {
      'daily':        'Quotidien',
      'weekly':       'Hebdomadaire',
      'biweekly':     'Bimensuel',
      'monthly':      'Mensuel',
      'hebdomadaire': 'Hebdomadaire',
      'bimensuelle':  'Bimensuel',
      'mensuelle':    'Mensuel',
      'ponctuelle':   'Ponctuel',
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
