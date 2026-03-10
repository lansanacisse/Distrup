import 'package:flutter/material.dart';
import '../../constants/theme.dart';

class PrivacyScreen extends StatelessWidget {
  const PrivacyScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      appBar: AppBar(
        backgroundColor: AppColors.cream,
        elevation: 0,
        title: Text('Confidentialité',
            style: AppTextStyles.inter(size: 18, weight: FontWeight.w600)),
        leading: IconButton(
          icon:      const Icon(Icons.arrow_back, color: AppColors.darkGray),
          onPressed: () => Navigator.pop(context),
        ),
      ),
      body: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(20, 8, 20, 48),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const _Section(
              title: 'Notre engagement',
              body:  "FoodCampus a été conçu dans le respect de la vie privée de ses utilisateurs. "
                     "Nous ne collectons, ne stockons et ne vendons aucune donnée personnelle.",
            ),
            const _Section(
              title: 'Données stockées localement',
              body:  "La seule information conservée sur votre appareil est votre ville sélectionnée. "
                     "Cette donnée reste sur votre téléphone et n'est jamais transmise à nos serveurs.",
            ),
            const _Section(
              title: "Données collectées par l'application",
              body:  "FoodCampus ne collecte aucune donnée personnelle : pas de nom, "
                     "pas d'adresse e-mail, pas de numéro de téléphone, pas de localisation GPS. "
                     "Nous ne savons pas qui vous êtes.",
            ),
            const _Section(
              title: 'Suggestions envoyées',
              body:  "Si vous soumettez une suggestion d'association, les informations saisies "
                     "(nom, ville, description) sont stockées dans notre base de données uniquement "
                     "pour traitement interne. Aucune information sur l'auteur n'est enregistrée.",
            ),
            const _Section(
              title: 'Services tiers',
              body:  "L'application utilise Supabase pour stocker les données des associations. "
                     "Ces données sont publiques et ne contiennent aucune information personnelle. "
                     "Consultez la politique de Supabase sur supabase.com.",
            ),
            const _Section(
              title: 'Contact',
              body:  "Pour toute question relative à la confidentialité, contactez-nous via "
                     "le dépôt GitHub : github.com/lansanacisse/foodcampus",
            ),
            const SizedBox(height: 8),
            Text('Dernière mise à jour : mars 2025',
                style: AppTextStyles.inter(size: 12, color: AppColors.warmGray)),
          ],
        ),
      ),
    );
  }
}

class _Section extends StatelessWidget {
  final String title;
  final String body;
  const _Section({required this.title, required this.body});

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(title,
              style: AppTextStyles.inter(size: 15, weight: FontWeight.w700)),
          const SizedBox(height: 6),
          Text(body,
              style: AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
        ],
      ),
    );
  }
}
