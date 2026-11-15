import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:flutter/foundation.dart';
import '../models/association.dart';

/// Accès aux données Firestore.
///
/// Collections (voir firestore.rules) :
/// - `cities/{slug}` : { name, slug }
/// - `associations/{id}` : champs de [Association] + `city_slug`, `city_name`
/// - `suggestions/{id}` : création seule, via [sendSuggestion]
/// - `rate_limits/{uid}` : horodatage du dernier envoi, écrit avec la suggestion
class DataService {
  static FirebaseFirestore get _db => FirebaseFirestore.instance;

  /// Limite de Firestore pour un filtre `whereIn`.
  static const _whereInLimit = 30;

  static void _debugLog(String message) {
    if (kDebugMode) debugPrint(message);
  }

  static Future<List<Map<String, String>>> getCities() async {
    try {
      final snap = await _db.collection('cities').orderBy('name').get();
      _debugLog('[Firestore] getCities OK: ${snap.size} resultats');
      return snap.docs
          .map((d) => {
                'name': d.data()['name'] as String? ?? d.id,
                'slug': d.data()['slug'] as String? ?? d.id,
              })
          .toList();
    } catch (e) {
      _debugLog('[Firestore] getCities error: $e');
      return [];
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
      _debugLog('[Firestore] getAssociationsByCity OK: ${snap.size} resultats');
      return snap.docs.map((d) => Association.fromJson(d.id, d.data())).toList();
    } catch (e) {
      _debugLog('[Firestore] getAssociationsByCity error: $e');
      return [];
    }
  }

  static Future<Association?> getAssociationById(String id) async {
    try {
      final doc = await _db.collection('associations').doc(id).get();
      final data = doc.data();
      if (data == null || data['is_verified'] != true) return null;
      return Association.fromJson(doc.id, data);
    } catch (e) {
      // Les règles refusent la lecture d'une association non vérifiée.
      _debugLog('[Firestore] getAssociationById error: $e');
      return null;
    }
  }

  static Future<List<Association>> getAssociationsByIds(List<String> ids) async {
    if (ids.isEmpty) return [];
    try {
      final results = <Association>[];
      for (var i = 0; i < ids.length; i += _whereInLimit) {
        final chunk = ids.sublist(
            i, i + _whereInLimit > ids.length ? ids.length : i + _whereInLimit);
        final snap = await _db
            .collection('associations')
            .where(FieldPath.documentId, whereIn: chunk)
            .where('is_verified', isEqualTo: true)
            .get();
        results.addAll(snap.docs.map((d) => Association.fromJson(d.id, d.data())));
      }
      _debugLog('[Firestore] getAssociationsByIds OK: ${results.length} resultats');
      return results;
    } catch (e) {
      _debugLog('[Firestore] getAssociationsByIds error: $e');
      return [];
    }
  }

  /// Envoie une suggestion. L'utilisateur est connecté anonymement à la
  /// demande ; la suggestion et `rate_limits/{uid}` sont écrits dans le même
  /// lot pour que les règles Firestore imposent 2 minutes entre deux envois.
  static Future<bool> sendSuggestion(Map<String, String?> fields) async {
    try {
      final auth = FirebaseAuth.instance;
      final user = auth.currentUser ?? (await auth.signInAnonymously()).user;
      if (user == null) return false;

      final suggestion = _db.collection('suggestions').doc();
      final batch = _db.batch();
      batch.set(suggestion, {
        ...suggestionPayload(fields),
        'uid': user.uid,
        'status': 'pending',
        'submitted_at': FieldValue.serverTimestamp(),
      });
      batch.set(_db.collection('rate_limits').doc(user.uid), {
        'last_submitted_at': FieldValue.serverTimestamp(),
        'last_suggestion_id': suggestion.id,
      });
      await batch.commit();
      _debugLog('[Firestore] sendSuggestion OK');
      return true;
    } catch (e) {
      _debugLog('[Firestore] sendSuggestion error: $e');
      return false;
    }
  }

  /// Ne garde que les champs autorisés et non vides (les règles refusent
  /// tout autre champ).
  @visibleForTesting
  static Map<String, String> suggestionPayload(Map<String, String?> fields) {
    const allowed = [
      'name', 'city', 'frequency', 'address', 'day', 'time', 'description',
    ];
    return {
      for (final key in allowed)
        if (fields[key] != null && fields[key]!.isNotEmpty) key: fields[key]!,
    };
  }
}
