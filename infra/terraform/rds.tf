resource "aws_db_subnet_group" "postgres" {
  name       = "c2-postgres-subnets"
  subnet_ids = [aws_subnet.private_a.id, aws_subnet.private_b.id]
}

resource "aws_db_instance" "postgres" {
  identifier             = "c2-postgres"
  engine                 = "postgres"
  engine_version         = "16.3"
  instance_class         = "db.r6g.large"
  allocated_storage      = 100
  max_allocated_storage  = 1000
  storage_encrypted      = true
  db_name                = "platform_db"
  username               = "platform_admin"
  password               = var.db_password
  db_subnet_group_name   = aws_db_subnet_group.postgres.name
  vpc_security_group_ids = [aws_security_group.c2_backend.id]
  backup_retention_period = 30
  multi_az               = true
  skip_final_snapshot    = false
}

variable "db_password" {
  type      = string
  sensitive = true
}
