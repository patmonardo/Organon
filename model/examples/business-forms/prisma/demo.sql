INSERT INTO "Contact" (id, name, email, address, "updatedAt") VALUES
  (gen_random_uuid(), 'Ada Bell', 'ada@example.org', '12 Cedar Lane, Portland, OR', now()),
  (gen_random_uuid(), 'Daniel Park', 'daniel@example.org', '53 Brook Street, Bend, OR', now()),
  (gen_random_uuid(), 'Elena Ruiz', 'elena@example.org', '21 Harbor Way, Tacoma, WA', now()),
  (gen_random_uuid(), 'Jon Ellis', 'jon@example.org', '', now()),
  (gen_random_uuid(), 'Mira Sen', 'mira@example.org', '84 Orchard Way, Seattle, WA', now()),
  (gen_random_uuid(), 'Nora Cho', 'nora@example.org', '7 Maple Street, Eugene, OR', now())
ON CONFLICT (email) DO NOTHING;
