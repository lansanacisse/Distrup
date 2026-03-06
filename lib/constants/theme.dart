import 'package:flutter/material.dart';
import 'package:google_fonts/google_fonts.dart';

// ─── Couleurs (issues du prototype Figma) ────────────────────────────────────

class AppColors {
  static const terracotta     = Color(0xFFE07856);
  static const terracottaDark = Color(0xFFC96542);
  static const sage           = Color(0xFF9CA986);
  static const sageLight      = Color(0xFFB8C8A8);
  static const cream          = Color(0xFFFAF8F5);
  static const white          = Color(0xFFFFFFFF);
  static const muted          = Color(0xFFF0EDE8);
  static const darkGray       = Color(0xFF2D2D2D);
  static const warmGray       = Color(0xFF8A8A8A);
  static const border         = Color(0x1A2D2D2D);
}

// ─── Typographie ─────────────────────────────────────────────────────────────

class AppTextStyles {
  static TextStyle fraunces({
    double size = 16,
    FontWeight weight = FontWeight.w600,
    Color color = AppColors.darkGray,
  }) =>
      GoogleFonts.fraunces(fontSize: size, fontWeight: weight, color: color);

  static TextStyle inter({
    double size = 14,
    FontWeight weight = FontWeight.w400,
    Color color = AppColors.darkGray,
  }) =>
      GoogleFonts.inter(fontSize: size, fontWeight: weight, color: color);
}

// ─── Thème Material ──────────────────────────────────────────────────────────

ThemeData buildAppTheme() {
  return ThemeData(
    colorScheme: ColorScheme.fromSeed(
      seedColor: AppColors.terracotta,
      primary: AppColors.terracotta,
      secondary: AppColors.sage,
      surface: AppColors.cream,
    ),
    scaffoldBackgroundColor: AppColors.cream,
    useMaterial3: true,
    textTheme: GoogleFonts.interTextTheme(),
  );
}

// ─── Fréquences ──────────────────────────────────────────────────────────────

const Map<String, String> frequencyLabels = {
  'daily':        'Quotidien',
  'weekly':       'Hebdomadaire',
  'biweekly':     'Bimensuel',
  'monthly':      'Mensuel',
  'hebdomadaire': 'Hebdomadaire',
  'bimensuelle':  'Bimensuel',
  'mensuelle':    'Mensuel',
  'ponctuelle':   'Ponctuel',
};

const Map<String, Color> frequencyColors = {
  'daily':        AppColors.terracotta,
  'weekly':       AppColors.sage,
  'biweekly':     Color(0xFF5B8A8D),
  'monthly':      Color(0xFF9E7BB5),
  'hebdomadaire': AppColors.sage,
  'bimensuelle':  Color(0xFF5B8A8D),
  'mensuelle':    Color(0xFF9E7BB5),
  'ponctuelle':   AppColors.warmGray,
};
