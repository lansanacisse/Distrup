import 'package:flutter/material.dart';
import 'package:cached_network_image/cached_network_image.dart';
import 'package:url_launcher/url_launcher.dart';
import '../constants/theme.dart';
import '../models/association.dart';
import '../services/supabase_service.dart';
import '../services/storage_service.dart';
import '../utils/url_safety.dart';

class AssociationDetailScreen extends StatefulWidget {
  final String id;
  const AssociationDetailScreen({super.key, required this.id});

  @override
  State<AssociationDetailScreen> createState() =>
      _AssociationDetailScreenState();
}

class _AssociationDetailScreenState extends State<AssociationDetailScreen> {
  Association? _association;
  bool _loading = true;
  bool _favorite = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final isFav = StorageService.isFavorite(widget.id);
    final association = await SupabaseService.getAssociationById(widget.id);
    if (!mounted) return;
    setState(() {
      _association = association;
      _favorite = isFav;
      _loading = false;
    });
  }

  Future<void> _toggleFavorite() async {
    _favorite
        ? await StorageService.removeFavorite(widget.id)
        : await StorageService.addFavorite(widget.id);
    setState(() => _favorite = !_favorite);
  }

  Future<void> _openUrl(String url) async {
    final uri = UrlSafety.parse(url);
    if (!UrlSafety.isWebUrl(url) || uri == null) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Lien invalide ou non securise')),
        );
      }
      return;
    }

    try {
      if (!await launchUrl(uri, mode: LaunchMode.externalApplication)) {
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            const SnackBar(content: Text("Impossible d'ouvrir ce lien")),
          );
        }
      }
    } catch (_) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Lien invalide')),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Scaffold(
        backgroundColor: AppColors.cream,
        body: Center(
            child: CircularProgressIndicator(color: AppColors.terracotta)),
      );
    }
    if (_association == null) {
      return Scaffold(
        backgroundColor: AppColors.cream,
        appBar: AppBar(backgroundColor: AppColors.cream, elevation: 0),
        body: Center(
          child: Text('Association introuvable.',
              style: AppTextStyles.inter(color: AppColors.warmGray)),
        ),
      );
    }

    final a = _association!;
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: CustomScrollView(
        slivers: [
          _buildAppBar(a),
          SliverToBoxAdapter(child: _buildContent(a)),
        ],
      ),
    );
  }

  SliverAppBar _buildAppBar(Association a) {
    return SliverAppBar(
      expandedHeight: 260,
      pinned: true,
      backgroundColor: AppColors.white,
      leading: _CircleButton(
          icon: Icons.arrow_back, onTap: () => Navigator.pop(context)),
      actions: [
        _CircleButton(
          icon: _favorite ? Icons.favorite : Icons.favorite_border,
          filled: _favorite,
          onTap: _toggleFavorite,
        ),
      ],
      flexibleSpace: FlexibleSpaceBar(
        background: UrlSafety.isSecureImageUrl(a.image)
            ? CachedNetworkImage(
                imageUrl: a.image!,
                fit: BoxFit.cover,
                memCacheWidth: 800,
                memCacheHeight: 520,
                placeholder: (_, __) =>
                    const ColoredBox(color: AppColors.muted),
                errorWidget: (_, __, ___) =>
                    const ColoredBox(color: AppColors.muted),
              )
            : const ColoredBox(color: AppColors.muted),
      ),
    );
  }

  Widget _buildContent(Association a) {
    final address = [a.address, a.zipCode, a.cityName]
        .whereType<String>()
        .where((s) => s.isNotEmpty)
        .join(', ');

    final horaires = [
      a.freqLabel,
      if (a.dayOfWeek != null) a.dayOfWeek!,
      if (a.time != null) a.time! else if (a.schedule != null) a.schedule!,
    ].where((s) => s.isNotEmpty).join(' · ');

    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 20, 20, 40),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          _buildTitleRow(a),
          if (a.description != null) ...[
            const SizedBox(height: 10),
            Text(a.description!,
                style:
                    AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
          ],
          if (a.products.isNotEmpty) ...[
            const SizedBox(height: 12),
            _buildProductTags(a.products),
          ],
          const SizedBox(height: 20),
          if (address.isNotEmpty)
            _InfoCard(
                icon: Icons.location_on_outlined,
                title: 'Adresse',
                value: address),
          _InfoCard(
              icon: Icons.access_time, title: 'Horaires', value: horaires),
          if (UrlSafety.isWebUrl(a.website)) ...[
            const SizedBox(height: 24),
            _buildWebsiteButton(a.website!),
          ],
        ],
      ),
    );
  }

  Widget _buildTitleRow(Association a) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Expanded(
          child: Text(a.name,
              style: AppTextStyles.inter(size: 28, weight: FontWeight.w700)),
        ),
        if (a.isVerified)
          Container(
            margin: const EdgeInsets.only(top: 4),
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
            decoration: BoxDecoration(
              color: AppColors.sage.withValues(alpha: 0.12),
              borderRadius: BorderRadius.circular(8),
            ),
            child: Text('Vérifié',
                style: AppTextStyles.inter(
                    size: 11, weight: FontWeight.w600, color: AppColors.sage)),
          ),
      ],
    );
  }

  Widget _buildProductTags(List<String> products) {
    return Wrap(
      spacing: 8,
      runSpacing: 6,
      children: products
          .map((p) => Container(
                padding:
                    const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
                decoration: BoxDecoration(
                  color: AppColors.muted,
                  borderRadius: BorderRadius.circular(8),
                ),
                child: Text(p, style: AppTextStyles.inter(size: 12)),
              ))
          .toList(),
    );
  }

  Widget _buildWebsiteButton(String url) {
    return SizedBox(
      width: double.infinity,
      child: ElevatedButton.icon(
        onPressed: () => _openUrl(url),
        icon: const Icon(Icons.open_in_new, size: 18),
        label: Text("Voir le site / S'inscrire",
            style: AppTextStyles.inter(
                size: 16, weight: FontWeight.w600, color: AppColors.white)),
        style: ElevatedButton.styleFrom(
          backgroundColor: AppColors.terracotta,
          foregroundColor: AppColors.white,
          padding: const EdgeInsets.symmetric(vertical: 16),
          shape:
              RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
          elevation: 0,
        ),
      ),
    );
  }
}

class _CircleButton extends StatelessWidget {
  final IconData icon;
  final bool filled;
  final VoidCallback onTap;

  const _CircleButton({
    required this.icon,
    required this.onTap,
    this.filled = false,
  });

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: onTap,
      child: Container(
        margin: const EdgeInsets.all(8),
        width: 40,
        height: 40,
        decoration: BoxDecoration(
          color: filled
              ? AppColors.terracotta
              : Colors.white.withValues(alpha: 0.9),
          shape: BoxShape.circle,
        ),
        child: Icon(icon,
            color: filled ? AppColors.white : AppColors.darkGray, size: 20),
      ),
    );
  }
}

class _InfoCard extends StatelessWidget {
  final IconData icon;
  final String title;
  final String value;

  const _InfoCard({
    required this.icon,
    required this.title,
    required this.value,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: const EdgeInsets.only(bottom: 10),
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: AppColors.white,
        borderRadius: BorderRadius.circular(14),
        border: Border.all(color: AppColors.border),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 40,
            height: 40,
            decoration: BoxDecoration(
              color: AppColors.sage,
              borderRadius: BorderRadius.circular(10),
            ),
            child: Icon(icon, color: AppColors.white, size: 20),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title,
                    style:
                        AppTextStyles.inter(size: 13, weight: FontWeight.w600)),
                const SizedBox(height: 4),
                Text(value.trim(),
                    style: AppTextStyles.inter(
                        size: 14, color: AppColors.warmGray)),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
