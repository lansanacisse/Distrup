import 'package:flutter/material.dart';
import '../../constants/theme.dart';

class FaqScreen extends StatelessWidget {
  const FaqScreen({super.key});

  static const _items = [
    {
      'q': "À qui s'adresse FoodCampus ?",
      'a': "FoodCampus est destiné à tous les étudiants, en particulier ceux qui traversent "
           "une période de précarité financière. L'application est gratuite, sans inscription "
           "et sans condition.",
    },
    {
      'q': 'Les informations sont-elles fiables ?',
      'a': "Nous vérifions chaque association avant publication. Les associations marquées "
           "\"Vérifié\" ont été contrôlées par notre équipe. Les horaires peuvent évoluer — "
           "vérifiez directement auprès de l'association avant de vous déplacer.",
    },
    {
      'q': "Ma ville n'est pas disponible, que faire ?",
      'a': "Utilisez l'onglet \"Suggérer\" pour nous proposer une association dans votre ville. "
           "Nous l'examinerons et l'ajouterons si elle correspond à nos critères.",
    },
    {
      'q': 'Comment signaler une erreur ou une association fermée ?',
      'a': "Utilisez la fonctionnalité \"Suggérer\" pour nous envoyer une correction. "
           "Nous traitons chaque retour avec attention.",
    },
    {
      'q': "L'application fonctionne-t-elle hors ligne ?",
      'a': "Les données nécessitent une connexion internet pour être chargées. "
           "Une fois affichées, les informations restent visibles pendant votre session.",
    },
    {
      'q': 'FoodCampus collecte-t-il mes données ?',
      'a': "Nous ne collectons aucune donnée personnelle. Votre ville est sauvegardée "
           "localement sur votre appareil et n'est jamais transmise à nos serveurs.",
    },
    {
      'q': "L'application est-elle gratuite ?",
      'a': "Oui, FoodCampus est entièrement gratuite, sans publicité et sans abonnement. "
           "Elle le restera.",
    },
  ];

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      appBar: AppBar(
        backgroundColor: AppColors.cream,
        elevation: 0,
        title: Text('Aide et FAQ',
            style: AppTextStyles.inter(size: 18, weight: FontWeight.w600)),
        leading: IconButton(
          icon:      const Icon(Icons.arrow_back, color: AppColors.darkGray),
          onPressed: () => Navigator.pop(context),
        ),
      ),
      body: ListView.builder(
        padding:     const EdgeInsets.fromLTRB(20, 8, 20, 48),
        itemCount:   _items.length,
        itemBuilder: (_, i) => _FaqItem(
          question: _items[i]['q']!,
          answer:   _items[i]['a']!,
        ),
      ),
    );
  }
}

class _FaqItem extends StatefulWidget {
  final String question;
  final String answer;
  const _FaqItem({required this.question, required this.answer});

  @override
  State<_FaqItem> createState() => _FaqItemState();
}

class _FaqItemState extends State<_FaqItem> {
  bool _open = false;

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: const EdgeInsets.only(bottom: 10),
      decoration: BoxDecoration(
        color:        AppColors.white,
        borderRadius: BorderRadius.circular(14),
        border:       Border.all(color: AppColors.border),
      ),
      child: Column(
        children: [
          ListTile(
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
            onTap: () => setState(() => _open = !_open),
            title: Text(widget.question,
                style: AppTextStyles.inter(size: 14, weight: FontWeight.w600)),
            trailing: AnimatedRotation(
              turns:    _open ? 0.5 : 0,
              duration: const Duration(milliseconds: 200),
              child: const Icon(Icons.keyboard_arrow_down, color: AppColors.warmGray),
            ),
          ),
          if (_open)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
              child: Text(widget.answer,
                  style: AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
            ),
        ],
      ),
    );
  }
}
