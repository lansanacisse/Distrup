import 'package:flutter/material.dart';
import '../constants/theme.dart';

/// Message d'erreur centré avec un bouton « Réessayer ».
class ErrorState extends StatelessWidget {
  final String message;
  final VoidCallback onRetry;

  const ErrorState({super.key, required this.message, required this.onRetry});

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 32),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const Icon(Icons.wifi_off_rounded, size: 40, color: AppColors.warmGray),
            const SizedBox(height: 16),
            Text(
              message,
              textAlign: TextAlign.center,
              style: AppTextStyles.inter(size: 15, color: AppColors.darkGray),
            ),
            const SizedBox(height: 20),
            OutlinedButton.icon(
              onPressed: onRetry,
              icon: const Icon(Icons.refresh, color: AppColors.terracotta),
              label: Text('Réessayer',
                  style: AppTextStyles.inter(
                      size: 14, weight: FontWeight.w600, color: AppColors.terracotta)),
              style: OutlinedButton.styleFrom(
                side: const BorderSide(color: AppColors.terracotta),
                shape: const StadiumBorder(),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
