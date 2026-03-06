import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import '../constants/theme.dart';
import '../models/association.dart';
import '../services/storage_service.dart';
import '../services/supabase_service.dart';
import '../widgets/association_card.dart';
import '../widgets/app_logo.dart';
import 'city_selector_screen.dart';

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  Map<String, String>? _city;
  List<Association> _associations = [];
  List<String> _favorites = [];
  bool _loading = true;
  String _search = '';
  String? _activeFilter;
  bool _showFilters = false;

  final _searchCtrl = TextEditingController();

  static const _filters = [
    {'key': null,        'label': 'Tous'},
    {'key': 'daily',     'label': 'Quotidien'},
    {'key': 'weekly',    'label': 'Hebdomadaire'},
    {'key': 'biweekly',  'label': 'Bimensuel'},
    {'key': 'monthly',   'label': 'Mensuel'},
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
      // Récupérer l'id de la ville depuis Supabase
      final cities = await SupabaseService.getCities();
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
        color: AppColors.terracotta,
        onRefresh: _fetchAssociations,
        child: CustomScrollView(
          slivers: [
            SliverToBoxAdapter(child: _buildHeader()),
            SliverToBoxAdapter(child: _buildSearchBar()),
            SliverToBoxAdapter(child: _buildFilterSection()),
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
                    association: _filtered[i],
                    isFavorite: _favorites.contains(_filtered[i].id),
                    onTap: () => context.push('/association/${_filtered[i].id}'),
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
      child: Padding(
        padding: const EdgeInsets.fromLTRB(24, 28, 24, 16),
        child: Column(
          children: [
            const AppLogo(size: 64),
            const SizedBox(height: 12),
            Text('FoodCampus',
                style: AppTextStyles.fraunces(size: 32, weight: FontWeight.w700)),
            const SizedBox(height: 4),
            Text(
              "L'aide alimentaire étudiante,\naccessible en un instant.",
              textAlign: TextAlign.center,
              style: AppTextStyles.inter(size: 15, color: AppColors.warmGray),
            ),
            const SizedBox(height: 16),
            // Pill ville
            GestureDetector(
              onTap: () async {
                final selected = await Navigator.push<Map<String, String>>(
                  context,
                  MaterialPageRoute(builder: (_) => CitySelectorScreen(current: _city)),
                );
                if (selected != null) {
                  await StorageService.saveCity(selected);
                  setState(() { _city = selected; _associations = []; });
                  _fetchAssociations();
                }
              },
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                decoration: BoxDecoration(
                  color: AppColors.white,
                  borderRadius: BorderRadius.circular(99),
                  border: Border.all(color: AppColors.terracotta, width: 2),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    const Icon(Icons.location_on, color: AppColors.terracotta, size: 18),
                    const SizedBox(width: 6),
                    Text(
                      _city?['name'] ?? '',
                      style: AppTextStyles.inter(size: 14, weight: FontWeight.w500),
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 12),
            Align(
              alignment: Alignment.centerLeft,
              child: Text(
                '${_filtered.length} distribution${_filtered.length > 1 ? 's' : ''} disponible${_filtered.length > 1 ? 's' : ''} à ${_city?['name'] ?? ''}',
                style: AppTextStyles.inter(size: 13, color: AppColors.warmGray),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildSearchBar() {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
      child: Container(
        decoration: BoxDecoration(
          color: AppColors.white,
          borderRadius: BorderRadius.circular(14),
          border: Border.all(color: AppColors.border),
          boxShadow: const [BoxShadow(color: Color(0x0A000000), blurRadius: 4)],
        ),
        child: TextField(
          controller: _searchCtrl,
          onChanged: (v) => setState(() => _search = v),
          style: AppTextStyles.inter(size: 15),
          decoration: InputDecoration(
            hintText: 'Rechercher une association...',
            hintStyle: AppTextStyles.inter(size: 15, color: AppColors.warmGray),
            prefixIcon: const Icon(Icons.search, color: AppColors.warmGray),
            border: InputBorder.none,
            contentPadding: const EdgeInsets.symmetric(vertical: 14),
          ),
        ),
      ),
    );
  }

  Widget _buildFilterSection() {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Bouton filtres
          GestureDetector(
            onTap: () => setState(() => _showFilters = !_showFilters),
            child: AnimatedContainer(
              duration: const Duration(milliseconds: 200),
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 9),
              decoration: BoxDecoration(
                color: _showFilters ? AppColors.sage : AppColors.white,
                borderRadius: BorderRadius.circular(12),
                border: Border.all(
                  color: _showFilters ? AppColors.sage : AppColors.border,
                  width: 2,
                ),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(Icons.tune,
                      color: _showFilters ? AppColors.white : AppColors.darkGray, size: 18),
                  const SizedBox(width: 6),
                  Text('Filtres',
                      style: AppTextStyles.inter(
                        size: 14,
                        weight: FontWeight.w500,
                        color: _showFilters ? AppColors.white : AppColors.darkGray,
                      )),
                  if (_activeFilter != null) ...[
                    const SizedBox(width: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 1),
                      decoration: BoxDecoration(
                        color: AppColors.white,
                        borderRadius: BorderRadius.circular(10),
                      ),
                      child: Text('1',
                          style: AppTextStyles.inter(
                              size: 11, weight: FontWeight.w700, color: AppColors.sage)),
                    ),
                  ],
                ],
              ),
            ),
          ),
          // Panel filtres
          AnimatedSize(
            duration: const Duration(milliseconds: 250),
            curve: Curves.easeInOut,
            child: _showFilters
                ? Container(
                    margin: const EdgeInsets.only(top: 8),
                    padding: const EdgeInsets.all(16),
                    decoration: BoxDecoration(
                      color: AppColors.white,
                      borderRadius: BorderRadius.circular(14),
                      border: Border.all(color: AppColors.border),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text('Fréquence',
                            style: AppTextStyles.inter(size: 14, weight: FontWeight.w600)),
                        const SizedBox(height: 10),
                        Wrap(
                          spacing: 8,
                          runSpacing: 6,
                          children: _filters.map((f) {
                            final key = f['key'];
                            final active = _activeFilter == key;
                            return GestureDetector(
                              onTap: () => setState(() => _activeFilter = key as String?),
                              child: AnimatedContainer(
                                duration: const Duration(milliseconds: 150),
                                padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                                decoration: BoxDecoration(
                                  color: active ? AppColors.terracotta : AppColors.muted,
                                  borderRadius: BorderRadius.circular(10),
                                ),
                                child: Text(
                                  f['label'] as String,
                                  style: AppTextStyles.inter(
                                    size: 13,
                                    weight: FontWeight.w500,
                                    color: active ? AppColors.white : AppColors.darkGray,
                                  ),
                                ),
                              ),
                            );
                          }).toList(),
                        ),
                      ],
                    ),
                  )
                : const SizedBox.shrink(),
          ),
        ],
      ),
    );
  }

  Widget _buildEmpty() {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(40),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const Text('🔍', style: TextStyle(fontSize: 48)),
            const SizedBox(height: 12),
            Text('Aucune association trouvée',
                style: AppTextStyles.fraunces(size: 18, weight: FontWeight.w600),
                textAlign: TextAlign.center),
            const SizedBox(height: 8),
            Text('Modifiez votre recherche ou vos filtres.',
                style: AppTextStyles.inter(size: 14, color: AppColors.warmGray),
                textAlign: TextAlign.center),
          ],
        ),
      ),
    );
  }
}
