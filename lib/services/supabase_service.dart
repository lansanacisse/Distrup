import 'package:flutter/foundation.dart';
import 'package:supabase_flutter/supabase_flutter.dart';
import '../models/association.dart';

class SupabaseService {
  static SupabaseClient get _client => Supabase.instance.client;

  // ─── Villes ────────────────────────────────────────────────────────────────

  static Future<List<Map<String, dynamic>>> getCities() async {
    try {
      final response = await _client.from('cities').select().order('name');
      return List<Map<String, dynamic>>.from(response as List);
    } on PostgrestException catch (e) {
      debugPrint('[Supabase] getCities error: ${e.message}');
      return [];
    } catch (e) {
      debugPrint('[Supabase] getCities network error: $e');
      return [];
    }
  }

  // ─── Associations ──────────────────────────────────────────────────────────

  static Future<List<Association>> getAssociationsByCity(String cityId) async {
    try {
      final response = await _client
          .from('associations')
          .select('*, cities(*)')
          .eq('city_id', cityId)
          .eq('is_verified', true)
          .order('name');
      return (response as List)
          .map((e) => Association.fromJson(e as Map<String, dynamic>))
          .toList();
    } on PostgrestException catch (e) {
      debugPrint('[Supabase] getAssociationsByCity error: ${e.message}');
      return [];
    } catch (e) {
      debugPrint('[Supabase] getAssociationsByCity network error: $e');
      return [];
    }
  }

  static Future<Association?> getAssociationById(String id) async {
    try {
      final response = await _client
          .from('associations')
          .select('*, cities(*)')
          .eq('id', id)
          .single();
      return Association.fromJson(response as Map<String, dynamic>);
    } on PostgrestException catch (e) {
      debugPrint('[Supabase] getAssociationById error: ${e.message}');
      return null;
    } catch (e) {
      debugPrint('[Supabase] getAssociationById network error: $e');
      return null;
    }
  }

  static Future<List<Association>> getAssociationsByIds(List<String> ids) async {
    if (ids.isEmpty) return [];
    try {
      final response = await _client
          .from('associations')
          .select('*, cities(*)')
          .inFilter('id', ids);
      return (response as List)
          .map((e) => Association.fromJson(e as Map<String, dynamic>))
          .toList();
    } on PostgrestException catch (e) {
      debugPrint('[Supabase] getAssociationsByIds error: ${e.message}');
      return [];
    } catch (e) {
      debugPrint('[Supabase] getAssociationsByIds network error: $e');
      return [];
    }
  }

  // ─── Suggestions ───────────────────────────────────────────────────────────

  /// Retourne true si l'insertion a réussi, false sinon.
  static Future<bool> sendSuggestion(Map<String, dynamic> data) async {
    try {
      await _client.from('suggestions').insert(data);
      return true;
    } on PostgrestException catch (e) {
      debugPrint('[Supabase] sendSuggestion error: ${e.message}');
      return false;
    } catch (e) {
      debugPrint('[Supabase] sendSuggestion network error: $e');
      return false;
    }
  }
}