resource "aws_kms_key" "dek" {
  description             = "DEK wrapping key"
  enable_key_rotation     = true
  deletion_window_in_days = 30
}

resource "aws_kms_alias" "dek" {
  name          = "alias/c2-dek"
  target_key_id = aws_kms_key.dek.key_id
}

resource "aws_secretsmanager_secret" "master_key" {
  name        = "c2/master-key"
  description = "Master key for control plane"
}

resource "aws_secretsmanager_secret_version" "master_key" {
  secret_id     = aws_secretsmanager_secret.master_key.id
  secret_string = random_password.master_key.result
}

resource "random_password" "master_key" {
  length  = 44
  special = false
}
