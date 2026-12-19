-- Page où l'on s'inscrit à une distribution. Absente s'il n'y a pas d'inscription.
ALTER TABLE distributions ADD COLUMN registration_url text CHECK (registration_url ~* '^https?://');
