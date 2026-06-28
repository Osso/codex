ALTER TABLE threads ADD COLUMN name TEXT;

UPDATE threads
SET name = title
WHERE trim(title) <> ''
  AND (first_user_message IS NULL OR trim(first_user_message) = '' OR trim(title) <> trim(first_user_message))
  AND (preview IS NULL OR trim(preview) = '' OR trim(title) <> trim(preview));
