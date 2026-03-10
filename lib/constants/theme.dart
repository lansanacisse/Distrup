import 'package:flutter/material.dart';
import 'package:google_fonts/google_fonts.dart';

// Couleurs
class AppColors {
  static const terracotta     = Color.fromARGB(255, 18, 19, 18);
  static const terracottaDark = Color(0xFFC96542);
  static const sage           = Color.fromARGB(255, 91, 134, 15);
  static const sageLight      = Color.fromARGB(255, 42, 80, 4);
  static const cream          = Color(0xFFFAF8F5);
  static const white          = Color(0xFFFFFFFF);
  static const muted          = Color(0xFFF0EDE8);
  static const darkGray       = Color(0xFF2D2D2D);
  static const warmGray       = Color.fromARGB(255, 14, 13, 13);
  static const border         = Color(0x1A2D2D2D);
}

// Typographie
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

// Thème Material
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

// Fréquences
const Map<String, String> frequencyLabels = {
  'weekly':  'Par semaine',
  'monthly': 'Par mois',
};

const Map<String, Color> frequencyColors = {
  'weekly':  Color.fromARGB(255, 91, 134, 15),
  'monthly': Color(0xFFC96542),
};