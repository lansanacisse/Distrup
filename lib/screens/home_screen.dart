import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import '../constants/theme.dart';
import '../models/association.dart';
import '../services/storage_service.dart';
import '../services/supabase_service.dart';
import '../widgets/association_card.dart';

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  Map<String, String>? _city;
  List<Association>    _associations = [];
  List<String>         _favorites    = [];
  bool                 _loading      = true;
  String               _search       = '';
  String?              _activeFilter;

  final _searchCtrl = TextEditingController();

  static const _filters = [
    {'key': null,      'label': 'Tous'},
    {'key': 'weekly',  'label': 'Par semaine'},
    {'key': 'monthly', 'label': 'Par mois'},
  ];

  @override
  void initState() {
    super.initState();
    _init();
  }

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  Future<void> _init() async {
    final city = await StorageService.getSavedCity();
    if (city == null && mounted) { context.go('/'); return; }
    final favs = await StorageService.getFavorites();
    setState(() { _city = city; _favorites = favs; });
    await _fetchAssociations();
  }

  Future<void> _fetchAssociations() async {
    if (_city == null) return;
    setState(() => _loading = true);
    try {
      final cities  = await SupabaseService.getCities();
      final cityRow = cities.firstWhere(
        (c) => c['slug'] == _city!['slug'],
        orElse: () => {},
      );
      if (cityRow.isEmpty) { setState(() => _loading = false); return; }
      final assocs = await SupabaseService.getAssociationsByCity(cityRow['id'] as String);
      setState(() { _associations = assocs; _loading = false; });
    } catch (_) {
      setState(() => _loading = false);
    }
  }

  Future<void> _toggleFavorite(String id) async {
    if (_favorites.contains(id)) {
      await StorageService.removeFavorite(id);
      setState(() => _favorites.remove(id));
    } else {
      await StorageService.addFavorite(id);
      setState(() => _favorites.add(id));
    }
  }

  List<Association> get _filtered => _associations.where((a) {
    final matchSearch = _search.isEmpty ||
        a.name.toLowerCase().contains(_search.toLowerCase()) ||
        (a.description ?? '').toLowerCase().contains(_search.toLowerCase());
    final matchFilter = _activeFilter == null || a.frequency == _activeFilter;
    return matchSearch && matchFilter;
  }).toList();

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: RefreshIndicator(
        color:    AppColors.terracotta,
        onRefresh: _fetchAssociations,
        child: CustomScrollView(
          slivers: [
            SliverToBoxAdapter(child: _buildHeader()),
            SliverToBoxAdapter(child: _buildSearchBar()),
            SliverToBoxAdapter(child: _buildFilterChips()),
            if (_loading)
              const SliverFillRemaining(
                child: Center(child: CircularProgressIndicator(color: AppColors.terracotta)),
              )
            else if (_filtered.isEmpty)
              SliverFillRemaining(child: _buildEmpty())
            else
              SliverList(
                delegate: SliverChildBuilderDelegate(
                  (_, i) => AssociationCard(
                    association:      _filtered[i],
                    isFavorite:       _favorites.contains(_filtered[i].id),
                    onTap:            () => context.push('/association/${_filtered[i].id}'),
                    onToggleFavorite: () => _toggleFavorite(_filtered[i].id),
                  ),
                  childCount: _filtered.length,
                ),
              ),
          ],
        ),
      ),
    );
  }

  Widget _buildHeader() {
    return SafeArea(
      bottom: false,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(24, 32, 24, 24),
        child: Column(
          children: [
            Text('FoodCampus',
                style: AppTextStyles.inter(size: 32, weight: FontWeight.w800)),
            const SizedBox(height: 8),
            Text(
              "L'aide alimentaire étudiante,\naccessible en un instant.",
              textAlign: TextAlign.center,
              style: AppTextStyles.inter(size: 15, color: AppColors.warmGray),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildSearchBar() {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16),
      child: Container(
        decoration: BoxDecoration(
          color:        AppColors.white,
          borderRadius: BorderRadius.circular(16),
          border:       Border.all(color: AppColors.border),
          boxShadow:    [BoxShadow(color: Colors.black.withOpacity(0.04), blurRadius: 8, offset: const Offset(0, 2))],
        ),
        child: TextField(
          controller: _searchCtrl,
          onChanged:  (v) => setState(() => _search = v),
          style: AppTextStyles.inter(size: 15),
          decoration: InputDecoration(
            hintText:        'Rechercher une association...',
            hintStyle:       AppTextStyles.inter(size: 15, color: AppColors.warmGray),
            prefixIcon:      const Icon(Icons.search, color: AppColors.warmGray),
            border:          InputBorder.none,
            contentPadding:  const EdgeInsets.symmetric(vertical: 16),
          ),
        ),
      ),
    );
  }

  Widget _buildFilterChips() {
    return Container(
      height: 60, // Hauteur ajustée pour ne pas couper les puces
      padding: const EdgeInsets.only(top: 16, bottom: 4),
      child: ListView.separated(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: 16),
        itemCount: _filters.length,
        separatorBuilder: (_, __) => const SizedBox(width: 8),
        itemBuilder: (_, i) {
          final key    = _filters[i]['key'] as String?;
          final label  = _filters[i]['label'] as String;
          final active = _activeFilter == key;
          return GestureDetector(
            onTap: () => setState(() => _activeFilter = key),
            child: AnimatedContainer(
              duration: const Duration(milliseconds: 150),
              padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 8),
              decoration: BoxDecoration(
                color:        active ? AppColors.terracotta : AppColors.white,
                borderRadius: BorderRadius.circular(99),
                border:       Border.all(
                  color: active ? AppColors.terracotta : AppColors.border,
                  width: 1.5,
                ),
              ),
              child: Center(
                child: Text(label,
                    style: AppTextStyles.inter(
                      size:   13,
                      weight: active ? FontWeight.w600 : FontWeight.w500,
                      color:  active ? AppColors.white : AppColors.darkGray,
                    )),
              ),
            ),
          );
        },
      ),
    );
  }

  Widget _buildEmpty() {
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const Text('🔍', style: TextStyle(fontSize: 48)),
          const SizedBox(height: 16),
          Text('Aucune association trouvée',
              style: AppTextStyles.inter(size: 18, weight: FontWeight.w600)),
          const SizedBox(height: 8),
          Text('Essayez de modifier vos filtres',
              style: AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
        ],
      ),
    );
  }
}