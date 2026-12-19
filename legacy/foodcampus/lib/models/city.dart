/// Ville couverte par l'application.
///
/// Firestore : `cities/{slug}` avec les champs `name` et `slug`.
/// Le `slug` sert aussi de clé `city_slug` dans `associations`.
class City {
  final String name;
  final String slug;

  const City({required this.name, required this.slug});

  /// Document Firestore (l'identifiant du document est le slug).
  factory City.fromFirestore(String id, Map<String, dynamic> data) => City(
        name: (data['name'] as String?) ?? id,
        slug: (data['slug'] as String?) ?? id,
      );

  /// Format de stockage local (SharedPreferences). Renvoie null si invalide.
  static City? tryFromJson(Object? json) {
    if (json is! Map) return null;
    final name = json['name'];
    final slug = json['slug'];
    if (name is! String || slug is! String || name.isEmpty || slug.isEmpty) {
      return null;
    }
    return City(name: name, slug: slug);
  }

  Map<String, String> toJson() => {'name': name, 'slug': slug};

  @override
  bool operator ==(Object other) =>
      other is City && other.slug == slug && other.name == name;

  @override
  int get hashCode => Object.hash(name, slug);

  @override
  String toString() => 'City($slug)';
}
