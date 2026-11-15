import '../models/city.dart';

/// Villes affichées si Firestore est injoignable ou que `cities` est vide.
/// Les slugs doivent correspondre aux documents `cities/{slug}` et au champ
/// `city_slug` des associations (voir firebase/schema.md).
const List<City> kFallbackCities = [
  City(name: 'Paris',            slug: 'paris'),
  City(name: 'Lyon',             slug: 'lyon'),
  City(name: 'Marseille',        slug: 'marseille'),
  City(name: 'Toulouse',         slug: 'toulouse'),
  City(name: 'Nice',             slug: 'nice'),
  City(name: 'Nantes',           slug: 'nantes'),
  City(name: 'Lille',            slug: 'lille'),
  City(name: 'Strasbourg',       slug: 'strasbourg'),
  City(name: 'Rennes',           slug: 'rennes'),
  City(name: 'Grenoble',         slug: 'grenoble'),
  City(name: 'Montpellier',      slug: 'montpellier'),
  City(name: 'Clermont-Ferrand', slug: 'clermont-ferrand'),
  City(name: 'Dijon',            slug: 'dijon'),
  City(name: 'Tours',            slug: 'tours'),
  City(name: 'Nancy',            slug: 'nancy'),
];
