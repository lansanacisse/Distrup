import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import '../constants/theme.dart';
import '../models/association.dart';
import '../services/storage_service.dart';
import '../services/data_service.dart';
import '../widgets/association_card.dart';
import '../widgets/error_state.dart';

class FavoritesScreen extends StatefulWidget {
  const FavoritesScreen({super.key});

  @override
  State<FavoritesScreen> createState() => _FavoritesScreenState();
}

class _FavoritesScreenState extends State<FavoritesScreen> {
  List<Association> _favorites   = [];
  List<String>      _favoriteIds = [];
  bool              _loading     = true;
  String?           _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() { _loading = true; _error = null; });
    final ids = StorageService.getFavorites();
    try {
      final data = await DataService.getAssociationsByIds(ids);
      if (!mounted) return;
      setState(() { _favoriteIds = ids; _favorites = data; _loading = false; });
    } on DataException catch (e) {
      if (!mounted) return;
      setState(() { _error = e.message; _loading = false; });
    }
  }

  Future<void> _remove(String id) async {
    await StorageService.removeFavorite(id);
    if (!mounted) return;
    setState(() {
      _favoriteIds.remove(id);
      _favorites.removeWhere((a) => a.id == id);
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: SafeArea(
        child: _loading
            ? const Center(child: CircularProgressIndicator(color: AppColors.terracotta))
            : _error != null
                ? ErrorState(message: _error!, onRetry: _load)
                : _favorites.isEmpty
                ? _buildEmpty()
                : CustomScrollView(
                    slivers: [
                      SliverToBoxAdapter(child: _buildHeader()),
                      SliverList(
                        delegate: SliverChildBuilderDelegate(
                          (_, i) => AssociationCard(
                            association:      _favorites[i],
                            isFavorite:       true,
                            onTap:            () => context.push('/association/${_favorites[i].id}'),
                            onToggleFavorite: () => _remove(_favorites[i].id),
                          ),
                          childCount: _favorites.length,
                        ),
                      ),
                    ],
                  ),
      ),
    );
  }

  Widget _buildHeader() {
    final count = _favorites.length;
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 24, 20, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Mes Favoris',
              style: AppTextStyles.inter(size: 28, weight: FontWeight.w700)),
          const SizedBox(height: 4),
          Text(
            '$count association${count > 1 ? 's' : ''} '
            'enregistrée${count > 1 ? 's' : ''}',
            style: AppTextStyles.inter(size: 14, color: AppColors.warmGray),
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
            Container(
              width: 80, height: 80,
              decoration: const BoxDecoration(
                  color: AppColors.muted, shape: BoxShape.circle),
              child: const Center(
                  child: Text('🫰', style: TextStyle(fontSize: 32))),
            ),
            const SizedBox(height: 16),
            Text('Aucun favori',
                style: AppTextStyles.inter(size: 20, weight: FontWeight.w600)),
            const SizedBox(height: 8),
            Text('Retrouvez vos distributions préférées ici',
                style: AppTextStyles.inter(size: 14, color: AppColors.warmGray),
                textAlign: TextAlign.center),
          ],
        ),
      ),
    );
  }
}
