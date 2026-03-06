import 'package:supabase_flutter/supabase_flutter.dart';
import '../models/association.dart';

class SupabaseService {
  static SupabaseClient get _client => Supabase.instance.client;

  // ─── Villes ────────────────────────────────────────────────────────────────

  static Future<List<Map<String, dynamic>>> getCities() async {
    final response = await _client
        .from('cities')
        .select()
        .order('name');
    return List<Map<String, dynamic>>.from(response as List);
  }

  // ─── Associations ──────────────────────────────────────────────────────────

  static Future<List<Association>> getAssociationsByCity(String cityId) async {
    final response = await _client
        .from('associations')
        .select('*, cities(*)')
        .eq('city_id', cityId)
        .eq('is_verified', true)
        .order('name');
    return (response as List).map((e) => Association.fromJson(e as Map<String, dynamic>)).toList();
  }

  static Future<Association?> getAssociationById(String id) async {
    final response = await _client
        .from('associations')
        .select('*, cities(*)')
        .eq('id', id)
        .single();
    return Association.fromJson(response as Map<String, dynamic>);
  }

  static Future<List<Association>> getAssociationsByIds(List<String> ids) async {
    if (ids.isEmpty) return [];
    final response = await _client
        .from('associations')
        .select('*, cities(*)')
        .inFilter('id', ids);
    return (response as List).map((e) => Association.fromJson(e as Map<String, dynamic>)).toList();
  }

  // ─── Suggestions ───────────────────────────────────────────────────────────

  static Future<void> sendSuggestion(Map<String, dynamic> data) async {
    await _client.from('suggestions').insert(data);
  }
}
