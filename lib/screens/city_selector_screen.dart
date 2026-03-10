import 'package:flutter/material.dart';
import '../constants/theme.dart';
import '../constants/cities.dart';
import '../services/supabase_service.dart';

class CitySelectorScreen extends StatefulWidget {
  final Map<String, String>? current;
  const CitySelectorScreen({super.key, this.current});

  @override
  State<CitySelectorScreen> createState() => _CitySelectorScreenState();
}

class _CitySelectorScreenState extends State<CitySelectorScreen> {
  List<Map<String, String>> _cities = [];
  String                    _search = '';
  final _ctrl = TextEditingController();

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  // ── Data ──────────────────────────────────────────────────────────────────

  Future<void> _load() async {
    try {
      final data = await SupabaseService.getCities();
      setState(() {
        _cities = data.isNotEmpty
            ? data.map((c) => {
                'name': c['name'] as String,
                'slug': c['slug'] as String,
              }).toList()
            : List<Map<String, String>>.from(kCities);
      });
    } catch (_) {
      setState(() => _cities = List<Map<String, String>>.from(kCities));
    }
  }

  // ── Computed ──────────────────────────────────────────────────────────────

  List<Map<String, String>> get _filtered => _cities
      .where((c) => c['name']!.toLowerCase().contains(_search.toLowerCase()))
      .toList();

  // ── Build ─────────────────────────────────────────────────────────────────

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      appBar: AppBar(
        backgroundColor: AppColors.cream,
        elevation: 0,
        title: Text('Choisir une ville',
            style: AppTextStyles.inter(size: 20, weight: FontWeight.w600)),
        leading: IconButton(
          icon:      const Icon(Icons.close, color: AppColors.darkGray),
          onPressed: () => Navigator.pop(context),
        ),
      ),
      body: Column(
        children: [
          _buildSearchBar(),
          Expanded(child: _buildList()),
        ],
      ),
    );
  }

  // ── Widgets ───────────────────────────────────────────────────────────────

  Widget _buildSearchBar() {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
      child: Container(
        decoration: BoxDecoration(
          color:        AppColors.white,
          borderRadius: BorderRadius.circular(12),
          border:       Border.all(color: AppColors.border),
        ),
        child: TextField(
          controller: _ctrl,
          autofocus:  true,
          onChanged:  (v) => setState(() => _search = v),
          style: AppTextStyles.inter(size: 15),
          decoration: InputDecoration(
            hintText:       'Rechercher une ville...',
            hintStyle:      AppTextStyles.inter(size: 15, color: AppColors.warmGray),
            prefixIcon:     const Icon(Icons.search, color: AppColors.warmGray),
            border:         InputBorder.none,
            contentPadding: const EdgeInsets.symmetric(vertical: 14),
          ),
        ),
      ),
    );
  }

  Widget _buildList() {
    return ListView.separated(
      itemCount: _filtered.length,
      separatorBuilder: (_, __) => Divider(height: 1, color: AppColors.border),
      itemBuilder: (_, i) {
        final city     = _filtered[i];
        final selected = widget.current?['slug'] == city['slug'];
        return ListTile(
          tileColor: selected ? AppColors.sage.withOpacity(0.1) : null,
          title: Text(
            city['name']!,
            style: AppTextStyles.inter(
              size:   16,
              weight: selected ? FontWeight.w600 : FontWeight.w400,
              color:  selected ? AppColors.sage  : AppColors.darkGray,
            ),
          ),
          trailing: selected
              ? const Icon(Icons.check, color: AppColors.sage, size: 20)
              : null,
          onTap: () => Navigator.pop(context, city),
        );
      },
    );
  }
}
