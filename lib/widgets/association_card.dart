import 'package:flutter/material.dart';
import 'package:cached_network_image/cached_network_image.dart';
import '../models/association.dart';
import '../constants/theme.dart';

class AssociationCard extends StatelessWidget {
  final Association association;
  final bool isFavorite;
  final VoidCallback onTap;
  final VoidCallback onToggleFavorite;

  const AssociationCard({
    super.key,
    required this.association,
    required this.isFavorite,
    required this.onTap,
    required this.onToggleFavorite,
  });

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: onTap,
      child: Container(
        margin: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
        decoration: BoxDecoration(
          color: AppColors.white,
          borderRadius: BorderRadius.circular(20),
          border: Border.all(color: AppColors.border),
          boxShadow: const [
            BoxShadow(
              color: Color(0x14000000),
              blurRadius: 8,
              offset: Offset(0, 2),
            ),
          ],
        ),
        clipBehavior: Clip.hardEdge,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // ── Image header ──
            _buildImage(),
            // ── Contenu ──
            _buildContent(),
          ],
        ),
      ),
    );
  }

  Widget _buildImage() {
    return SizedBox(
      height: 160,
      child: Stack(
        children: [
          // Image
          Positioned.fill(
            child: association.image != null
                ? CachedNetworkImage(
                    imageUrl: association.image!,
                    fit: BoxFit.cover,
                    placeholder: (_, __) => Container(color: AppColors.muted),
                    errorWidget: (_, __, ___) => Container(color: AppColors.muted),
                  )
                : Container(color: AppColors.muted),
          ),
          // Badge fréquence
          Positioned(
            bottom: 10,
            left: 12,
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
              decoration: BoxDecoration(
                color: AppColors.sage.withValues(alpha: 0.12),
                borderRadius: BorderRadius.circular(99),
              ),
              child: Text(
                association.freqLabel,
                style: AppTextStyles.inter(
                  size: 11,
                  weight: FontWeight.w500,
                  color: AppColors.white,
                ),
              ),
            ),
          ),
          // Bouton favori
          Positioned(
            top: 12,
            right: 12,
            child: GestureDetector(
              onTap: onToggleFavorite,
              child: Container(
                width: 40,
                height: 40,
                decoration: BoxDecoration(
                  color: isFavorite
                      ? AppColors.terracotta
                      : Colors.white.withValues(alpha: 0.12),
                  shape: BoxShape.circle,
                  boxShadow: const [
                    BoxShadow(
                      color: Color(0x20000000),
                      blurRadius: 4,
                    ),
                  ],
                ),
                child: Icon(
                  isFavorite ? Icons.favorite : Icons.favorite_border,
                  color: isFavorite ? AppColors.white : AppColors.warmGray,
                  size: 20,
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildContent() {
    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Nom
          Text(
            association.name,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: AppTextStyles.inter(size: 17, weight: FontWeight.w600),
          ),
          const SizedBox(height: 4),
          // Description
          if (association.description != null)
            Text(
              association.description!,
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: AppTextStyles.inter(size: 13, color: AppColors.warmGray),
            ),
          const SizedBox(height: 8),
          // Adresse
          if (association.address != null)
            _infoRow(Icons.location_on_outlined, association.address!),
          const SizedBox(height: 4),
          // Horaire
          _infoRow(
            Icons.access_time,
            association.scheduleDisplay.isNotEmpty
                ? '${association.freqLabel} · ${association.scheduleDisplay}'
                : association.freqLabel,
          ),
          // Tags produits
          if (association.products.isNotEmpty) ...[
            const SizedBox(height: 10),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: association.products.take(3).map((p) => _tag(p)).toList()
                ..addAll(
                  association.products.length > 3
                      ? [_tag('+${association.products.length - 3}',
                              color: AppColors.warmGray)]
                      : [],
                ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _infoRow(IconData icon, String text) {
    return Row(
      children: [
        Icon(icon, size: 15, color: AppColors.sage),
        const SizedBox(width: 6),
        Expanded(
          child: Text(
            text,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: AppTextStyles.inter(size: 13, color: AppColors.darkGray),
          ),
        ),
      ],
    );
  }

  Widget _tag(String label, {Color? color}) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
        color: AppColors.muted,
        borderRadius: BorderRadius.circular(6),
      ),
      child: Text(
        label,
        style: AppTextStyles.inter(
          size: 11,
          color: color ?? AppColors.darkGray,
        ),
      ),
    );
  }
}
