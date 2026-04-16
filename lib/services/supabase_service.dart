import 'package:flutter/foundation.dart';
import 'package:supabase_flutter/supabase_flutter.dart';
import '../models/association.dart';
import 'storage_service.dart';

class SupabaseService {
  static SupabaseClient get _client => Supabase.instance.client;

  static void _debugLog(String message) {
    if (kDebugMode) {
      debugPrint(message);
    }
  }

  static Future<List<Map<String, dynamic>>> getCities() async {
    try {
      final response = await _client.from('cities').select().order('name');
      _debugLog('[Supabase] getCities OK: ${response.length} resultats');
      return List<Map<String, dynamic>>.from(response as List);
    } on PostgrestException catch (e) {
      _debugLog('[Supabase] getCities error: ${e.code}');
      return [];
    } catch (e) {
      _debugLog('[Supabase] getCities network error');
      return [];
    }
  }

  static Future<List<Association>> getAssociationsByCity(String cityId) async {
    try {
      final response = await _client
          .from('associations')
          .select('*, cities(*)')
          .eq('city_id', cityId)
          .eq('is_verified', true)
          .order('name');
      _debugLog(
          '[Supabase] getAssociationsByCity OK: ${response.length} resultats');
      return (response as List)
          .map((e) => Association.fromJson(e as Map<String, dynamic>))
          .toList();
    } on PostgrestException catch (e) {
      _debugLog('[Supabase] getAssociationsByCity error: ${e.code}');
      return [];
    } catch (e) {
      _debugLog('[Supabase] getAssociationsByCity network error');
      return [];
    }
  }

  static Future<Association?> getAssociationById(String id) async {
    try {
      final response = await _client
          .from('associations')
          .select('*, cities(*)')
          .eq('id', id)
          .eq('is_verified', true)
          .single();
      _debugLog('[Supabase] getAssociationById OK');
      return Association.fromJson(response);
    } on PostgrestException catch (e) {
      _debugLog('[Supabase] getAssociationById error: ${e.code}');
      return null;
    } catch (e) {
      _debugLog('[Supabase] getAssociationById network error');
      return null;
    }
  }

  static Future<List<Association>> getAssociationsByIds(
      List<String> ids) async {
    if (ids.isEmpty) return [];
    try {
      final response = await _client
          .from('associations')
          .select('*, cities(*)')
          .inFilter('id', ids)
          .eq('is_verified', true);
      _debugLog(
          '[Supabase] getAssociationsByIds OK: ${response.length} resultats');
      return (response as List)
          .map((e) => Association.fromJson(e as Map<String, dynamic>))
          .toList();
    } on PostgrestException catch (e) {
      _debugLog('[Supabase] getAssociationsByIds error: ${e.code}');
      return [];
    } catch (e) {
      _debugLog('[Supabase] getAssociationsByIds network error');
      return [];
    }
  }

  static Future<bool> sendSuggestion(Map<String, dynamic> data) async {
    try {
      await _client.rpc('submit_suggestion', params: {
        'name_input': data['name'],
        'city_input': data['city'],
        'frequency_input': data['frequency'],
        'address_input': data['address'],
        'day_input': data['day'],
        'time_input': data['time'],
        'description_input': data['description'],
        'client_fingerprint':
            data['client_fingerprint'] ?? StorageService.getClientFingerprint(),
      });
      _debugLog('[Supabase] sendSuggestion OK');
      return true;
    } on PostgrestException catch (e) {
      _debugLog('[Supabase] sendSuggestion error: ${e.code}');
      return false;
    } catch (e) {
      _debugLog('[Supabase] sendSuggestion network error');
      return false;
    }
  }
}
