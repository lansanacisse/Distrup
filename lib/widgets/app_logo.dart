import 'package:flutter/material.dart';
import '../constants/theme.dart';

class AppLogo extends StatelessWidget {
  final double size;
  const AppLogo({super.key, this.size = 64});

  @override
  Widget build(BuildContext context) {
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: AppColors.terracotta,
        shape: BoxShape.circle,
        boxShadow: const [
          BoxShadow(
            color: Color(0x30E07856),
            blurRadius: 16,
            offset: Offset(0, 4),
          ),
        ],
      ),
      child: Center(
        child: Text(
          '🥗',
          style: TextStyle(fontSize: size * 0.45),
        ),
      ),
    );
  }
}
