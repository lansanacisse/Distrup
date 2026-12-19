-- Données de référence réelles : les quinze villes déjà couvertes par
-- foodCampus (lib/constants/cities.dart) et les catégories de l'annuaire.

INSERT INTO cities (name, slug, postal_codes, region) VALUES
    ('Clermont-Ferrand', 'clermont-ferrand', '{63000,63100}', 'Auvergne-Rhône-Alpes'),
    ('Dijon', 'dijon', '{21000}', 'Bourgogne-Franche-Comté'),
    ('Grenoble', 'grenoble', '{38000,38100}', 'Auvergne-Rhône-Alpes'),
    ('Lille', 'lille', '{59000,59160,59260,59777,59800}', 'Hauts-de-France'),
    ('Lyon', 'lyon', '{69001,69002,69003,69004,69005,69006,69007,69008,69009}', 'Auvergne-Rhône-Alpes'),
    ('Marseille', 'marseille', '{13001,13002,13003,13004,13005,13006,13007,13008,13009,13010,13011,13012,13013,13014,13015,13016}', 'Provence-Alpes-Côte d''Azur'),
    ('Montpellier', 'montpellier', '{34000,34070,34080,34090}', 'Occitanie'),
    ('Nancy', 'nancy', '{54000,54100}', 'Grand Est'),
    ('Nantes', 'nantes', '{44000,44100,44200,44300}', 'Pays de la Loire'),
    ('Nice', 'nice', '{06000,06100,06200,06300}', 'Provence-Alpes-Côte d''Azur'),
    ('Paris', 'paris', '{75001,75002,75003,75004,75005,75006,75007,75008,75009,75010,75011,75012,75013,75014,75015,75016,75017,75018,75019,75020,75116}', 'Île-de-France'),
    ('Rennes', 'rennes', '{35000,35200,35700}', 'Bretagne'),
    ('Strasbourg', 'strasbourg', '{67000,67100,67200}', 'Grand Est'),
    ('Toulouse', 'toulouse', '{31000,31100,31200,31300,31400,31500}', 'Occitanie'),
    ('Tours', 'tours', '{37000,37100,37200}', 'Centre-Val de Loire');

INSERT INTO association_categories (name, slug) VALUES
    ('Association étudiante', 'association-etudiante'),
    ('Association caritative', 'association-caritative'),
    ('Épicerie solidaire', 'epicerie-solidaire'),
    ('Cuisine solidaire', 'cuisine-solidaire');
