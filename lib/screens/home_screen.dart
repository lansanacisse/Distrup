import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import '../constants/theme.dart';
import '../models/association.dart';
import '../models/city.dart';
import '../services/storage_service.dart';
import '../services/data_service.dart';
import '../widgets/association_card.dart';
import '../widgets/error_state.dart';

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  City?             _city;
  List<Association> _associations = [];
  List<String>      _favorites    = [];
  bool              _loading      = true;
  String?           _error;
  String            _search       = '';
  String?           _activeFilter;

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
    final city = StorageService.getSavedCity();
    if (city == null) {
      // Ville absente ou illisible : retour au choix de la ville.
      if (mounted) context.go('/');
      return;
    }
    setState(() {
      _city = city;
      _favorites = StorageService.getFavorites();
    });
    await _fetchAssociations();
  }

  Future<void> _fetchAssociations() async {
    final city = _city;
    if (city == null) return;
    setState(() { _loading = true; _error = null; });
    try {
      final assocs = await DataService.getAssociationsByCity(city.slug);
      if (!mounted) return;
      setState(() { _associations = assocs; _loading = false; });
    } on DataException catch (e) {
      if (!mounted) return;
      setState(() { _error = e.message; _loading = false; });
    }
  }

  Future<void> _toggleFavorite(String id) async {
    final wasFavorite = _favorites.contains(id);
    wasFavorite
        ? await StorageService.removeFavorite(id)
        : await StorageService.addFavorite(id);
    if (!mounted) return;
    setState(() => _favorites = StorageService.getFavorites());
  }

  List<Association> _applyFilters() {
    final q = _search.toLowerCase();
    return _associations.where((a) {
      final matchSearch = q.isEmpty ||
          a.name.toLowerCase().contains(q) ||
          (a.description ?? '').toLowerCase().contains(q);
      final matchFilter = _activeFilter == null || a.frequency == _activeFilter;
      return matchSearch && matchFilter;
    }).toList();
  }

  @override
  Widget build(BuildContext context) {
    final filtered = _applyFilters();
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
            else if (_error != null)
              SliverFillRemaining(
                child: ErrorState(message: _error!, onRetry: _fetchAssociations),
              )
            else if (filtered.isEmpty)
              SliverFillRemaining(child: _buildEmpty())
            else
              SliverList(
                delegate: SliverChildBuilderDelegate(
                  (_, i) => AssociationCard(
                    association:      filtered[i],
                    isFavorite:       _favorites.contains(filtered[i].id),
                    onTap:            () => context.push('/association/${filtered[i].id}'),
                    onToggleFavorite: () => _toggleFavorite(filtered[i].id),
                  ),
                  childCount: filtered.length,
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
            Text('foodCampus',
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
          boxShadow:    [BoxShadow(color: Colors.black.withValues(alpha: 0.04), blurRadius: 8, offset: const Offset(0, 2))],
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
      height: 60,
      padding: const EdgeInsets.only(top: 16, bottom: 4),
      child: ListView.separated(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: 16),
        itemCount: _filters.length,
        separatorBuilder: (_, __) => const SizedBox(width: 8),
        itemBuilder: (_, i) {
          final key    = _filters[i]['key'];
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
          const Text('🔍', style: TextStyle(fontSize: 32)),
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
