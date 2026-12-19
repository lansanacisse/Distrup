import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:flutter/foundation.dart';
import '../constants/cities.dart';
import '../models/association.dart';
import '../models/city.dart';
import '../models/suggestion.dart';

/// Erreur de chargement ou d'envoi, affichable à l'utilisateur.
class DataException implements Exception {
  final String message;
  const DataException(this.message);

  @override
  String toString() => 'DataException: $message';
}

/// Envoi refusé car trop rapproché du précédent.
class RateLimitedException extends DataException {
  const RateLimitedException()
      : super('Veuillez patienter avant une nouvelle suggestion.');
}

/// Accès aux données Firestore. Schéma : firebase/schema.md.
///
/// Les méthodes de lecture lèvent [DataException] en cas d'échec : les écrans
/// distinguent ainsi « aucun résultat » d'une erreur réseau.
class DataService {
  static FirebaseFirestore get _db => FirebaseFirestore.instance;

  /// Limite de Firestore pour un filtre `whereIn`.
  static const _whereInLimit = 30;

  static const _networkError =
      DataException('Impossible de charger les données. Vérifiez votre connexion.');

  static void _debugLog(String message) {
    if (kDebugMode) debugPrint('[Firestore] $message');
  }

  /// Villes en base, ou la liste de secours si Firestore est injoignable
  /// ou vide. Ne lève jamais d'exception.
  static Future<List<City>> getCities() async {
    try {
      final snap = await _db.collection('cities').orderBy('name').get();
      final cities =
          snap.docs.map((d) => City.fromFirestore(d.id, d.data())).toList();
      _debugLog('getCities: ${cities.length}');
      return cities.isNotEmpty ? cities : kFallbackCities;
    } catch (e) {
      _debugLog('getCities error: $e');
      return kFallbackCities;
    }
  }

  static Future<List<Association>> getAssociationsByCity(String citySlug) async {
    try {
      final snap = await _db
          .collection('associations')
          .where('city_slug', isEqualTo: citySlug)
          .where('is_verified', isEqualTo: true)
          .orderBy('name')
          .get();
      _debugLog('getAssociationsByCity: ${snap.size}');
      return _parse(snap.docs);
    } catch (e) {
      _debugLog('getAssociationsByCity error: $e');
      throw _networkError;
    }
  }

  /// Renvoie null si l'association n'existe pas ou n'est pas vérifiée.
  static Future<Association?> getAssociationById(String id) async {
    try {
      final doc = await _db.collection('associations').doc(id).get();
      final data = doc.data();
      if (data == null || data['is_verified'] != true) return null;
      return Association.tryFromFirestore(doc.id, data);
    } on FirebaseException catch (e) {
      // Les règles refusent la lecture d'une association non vérifiée.
      if (e.code == 'permission-denied') return null;
      _debugLog('getAssociationById error: ${e.code}');
      throw _networkError;
    } catch (e) {
      _debugLog('getAssociationById error: $e');
      throw _networkError;
    }
  }

  static Future<List<Association>> getAssociationsByIds(List<String> ids) async {
    if (ids.isEmpty) return [];
    try {
      final results = <Association>[];
      for (var i = 0; i < ids.length; i += _whereInLimit) {
        final end = (i + _whereInLimit).clamp(0, ids.length);
        final snap = await _db
            .collection('associations')
            .where(FieldPath.documentId, whereIn: ids.sublist(i, end))
            .where('is_verified', isEqualTo: true)
            .get();
        results.addAll(_parse(snap.docs));
      }
      results.sort((a, b) => a.name.toLowerCase().compareTo(b.name.toLowerCase()));
      _debugLog('getAssociationsByIds: ${results.length}');
      return results;
    } catch (e) {
      _debugLog('getAssociationsByIds error: $e');
      throw _networkError;
    }
  }

  static List<Association> _parse(
          List<QueryDocumentSnapshot<Map<String, dynamic>>> docs) =>
      docs
          .map((d) => Association.tryFromFirestore(d.id, d.data()))
          .whereType<Association>()
          .toList();

  /// Envoie une suggestion. L'utilisateur est connecté anonymement à la
  /// demande ; la suggestion et `rate_limits/{uid}` sont écrits dans le même
  /// lot pour que les règles imposent [Suggestion.minInterval] entre deux
  /// envois et une seule suggestion par lot.
  ///
  /// Lève [RateLimitedException] ou [DataException].
  static Future<void> sendSuggestion(Suggestion suggestion) async {
    if (!suggestion.isValid) {
      throw const DataException('Certains champs sont invalides ou trop longs.');
    }
    try {
      final auth = FirebaseAuth.instance;
      final user = auth.currentUser ?? (await auth.signInAnonymously()).user;
      if (user == null) throw const DataException('Connexion impossible.');

      final ref = _db.collection('suggestions').doc();
      final batch = _db.batch()
        ..set(ref, {
          ...suggestion.toFirestore(),
          'uid': user.uid,
          'status': 'pending',
          'submitted_at': FieldValue.serverTimestamp(),
        })
        ..set(_db.collection('rate_limits').doc(user.uid), {
          'last_submitted_at': FieldValue.serverTimestamp(),
          'last_suggestion_id': ref.id,
        });
      await batch.commit();
      _debugLog('sendSuggestion OK');
    } on DataException {
      rethrow;
    } on FirebaseException catch (e) {
      _debugLog('sendSuggestion error: ${e.code}');
      // Seule cause attendue d'un refus pour une suggestion valide : l'envoi
      // précédent date de moins de 2 minutes.
      if (e.code == 'permission-denied') throw const RateLimitedException();
      throw const DataException('Une erreur est survenue. Réessayez.');
    } catch (e) {
      _debugLog('sendSuggestion error: $e');
      throw const DataException('Une erreur est survenue. Réessayez.');
    }
  }
}
