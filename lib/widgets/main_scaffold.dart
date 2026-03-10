import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import '../constants/theme.dart';
import 'package:material_design_icons_flutter/material_design_icons_flutter.dart';


class MainScaffold extends StatelessWidget {
  final Widget child;
  const MainScaffold({super.key, required this.child});

static final _tabs = [
    _Tab(path: '/home',      icon: MdiIcons.homeOutline,       iconActive: MdiIcons.home,          label: 'Accueil'),
    _Tab(path: '/favorites', icon: MdiIcons.heartOutline,      iconActive: MdiIcons.heart,         label: 'Favoris'),
    _Tab(path: '/suggest',   icon: MdiIcons.plusCircleOutline, iconActive: MdiIcons.plusCircle,    label: 'Suggérer'),
    _Tab(path: '/reglages',  icon: MdiIcons.cogOutline,        iconActive: MdiIcons.cog,           label: 'Réglages'),
];

  int _currentIndex(String location) {
    for (int i = 0; i < _tabs.length; i++) {
      if (location.startsWith(_tabs[i].path)) return i;
    }
    return 0;
  }

  @override
  Widget build(BuildContext context) {
    final location  = GoRouterState.of(context).uri.toString();
    final current   = _currentIndex(location);
    final screenW   = MediaQuery.of(context).size.width;
    final iconSize  = screenW < 360 ? 20.0 : 22.0;
    final fontSize  = screenW < 360 ?  9.0 : 10.0;
    final barHeight = screenW < 360 ? 56.0 : 62.0;

    return Scaffold(
      body: child,
      bottomNavigationBar: Container(
        decoration: BoxDecoration(
          color: AppColors.white,
          border: Border(top: BorderSide(color: AppColors.border)),
          boxShadow: const [
            BoxShadow(color: Color(0x10000000), blurRadius: 12, offset: Offset(0, -2)),
          ],
        ),
        child: SafeArea(
          child: SizedBox(
            height: barHeight,
            child: Row(
              children: List.generate(_tabs.length, (i) {
                final active = i == current;
                return Expanded(
                  child: GestureDetector(
                    onTap: () => context.go(_tabs[i].path),
                    behavior: HitTestBehavior.opaque,
                    child: AnimatedContainer(
                      duration: const Duration(milliseconds: 200),
                      margin: const EdgeInsets.symmetric(horizontal: 6, vertical: 6),
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
                      decoration: BoxDecoration(
                        color: active ? AppColors.sage : Colors.transparent,
                        borderRadius: BorderRadius.circular(10),
                      ),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(
                            active ? _tabs[i].iconActive : _tabs[i].icon,
                            size: iconSize,
                            color: active ? AppColors.white : AppColors.warmGray,
                          ),
                          const SizedBox(height: 2),
                          Text(
                            _tabs[i].label,
                            style: AppTextStyles.inter(
                              size: fontSize,
                              weight: active ? FontWeight.w700 : FontWeight.w400,
                              color: active ? AppColors.white : AppColors.warmGray,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                );
              }),
            ),
          ),
        ),
      ),
    );
  }
}

class _Tab {
  final String path;
  final IconData icon;
  final IconData iconActive;
  final String label;
  _Tab({required this.path, required this.icon, required this.iconActive, required this.label});
}