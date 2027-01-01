//! A whole setup on AWS, for OpenTofu or Terraform: the app on Amazon ECS with
//! its own PostgreSQL database, bucket, network and roles.
//!
//! Owns: the template. It holds no secret: AWS makes the database's password,
//! keeps it in Secrets Manager and changes it every week, and the server reads
//! it there as its own role. The region and the size of the database are
//! variables of the tool, so they aren't written here.

use crate::{ecs, template, App, DeployError};

/// The longest name that still fits, with its ending, in what AWS allows for a
/// bucket: 63 characters, with the number of the account in front.
const LONGEST_NAME: usize = 44;

/// The `main.tf` for `app`. The database has no public address, takes only TLS
/// and only from the app, on a network of its own; the bucket can't be made
/// public. Neither is deleted with the setup while it holds data. At least one
/// instance always runs. Refused when the name is longer than 44 characters or
/// has two `-` in a row, which a database's name can't, or when the app asks for
/// more than 60 GB.
pub fn main_tf(app: &App) -> Result<String, DeployError> {
    if app.name.len() > LONGEST_NAME || app.name.contains("--") {
        return Err(DeployError::BadName(app.name.clone()));
    }
    let (cpu, memory) = ecs::size(app.memory_mb).ok_or(DeployError::BadNumber("memory"))?;
    Ok(template::filled(
        TEMPLATE,
        &[
            ("@NAME@", &app.name),
            ("@IMAGE@", &app.image),
            ("@PORT@", &app.port.to_string()),
            ("@HEALTH@", &app.health),
            ("@CPU@", &cpu.to_string()),
            ("@MEMORY@", &memory.to_string()),
            ("@MIN@", &app.min.max(1).to_string()),
            ("@MAX@", &app.max.to_string()),
        ],
    ))
}

const TEMPLATE: &str = r#"terraform {
  required_version = ">= 1.6"
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 6.23"
    }
    http = {
      source  = "hashicorp/http"
      version = "~> 3.5"
    }
  }
}

variable "region" {
  description = "Where everything runs, such as eu-central-1"
  type        = string
}

variable "database_class" {
  description = "The size of the database's machine"
  type        = string
  default     = "db.t4g.micro"
}

provider "aws" {
  region = var.region
}

data "aws_caller_identity" "current" {}

# The zones of the region, without those where ECS has no machines of its own.
data "aws_availability_zones" "all" {
  state            = "available"
  exclude_zone_ids = ["apne1-az3", "cac1-az4", "use1-az3", "usw1-az2"]

  filter {
    name   = "opt-in-status"
    values = ["opt-in-not-required"]
  }
}

resource "aws_vpc" "main" {
  cidr_block           = "10.0.0.0/16"
  enable_dns_hostnames = true
  tags                 = { Name = "@NAME@" }
}

resource "aws_internet_gateway" "main" {
  vpc_id = aws_vpc.main.id
}

resource "aws_route_table" "server" {
  vpc_id = aws_vpc.main.id

  route {
    cidr_block = "0.0.0.0/0"
    gateway_id = aws_internet_gateway.main.id
  }
}

resource "aws_subnet" "server" {
  count             = length(data.aws_availability_zones.all.names)
  vpc_id            = aws_vpc.main.id
  availability_zone = data.aws_availability_zones.all.names[count.index]
  cidr_block        = cidrsubnet(aws_vpc.main.cidr_block, 8, count.index)
}

resource "aws_route_table_association" "server" {
  count          = length(aws_subnet.server)
  subnet_id      = aws_subnet.server[count.index].id
  route_table_id = aws_route_table.server.id
}

# The database's part of the network has no way to the internet or from it.
resource "aws_subnet" "database" {
  count             = length(data.aws_availability_zones.all.names)
  vpc_id            = aws_vpc.main.id
  availability_zone = data.aws_availability_zones.all.names[count.index]
  cidr_block        = cidrsubnet(aws_vpc.main.cidr_block, 8, 100 + count.index)
}

# Marks the server for the database. ECS adds the group that lets its load
# balancer in.
resource "aws_security_group" "server" {
  name        = "server-@NAME@"
  description = "The server"
  vpc_id      = aws_vpc.main.id

  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }
}

resource "aws_security_group" "database" {
  name        = "database-@NAME@"
  description = "The database: only the server gets in"
  vpc_id      = aws_vpc.main.id

  ingress {
    from_port       = 5432
    to_port         = 5432
    protocol        = "tcp"
    security_groups = [aws_security_group.server.id]
  }
}

resource "aws_db_subnet_group" "main" {
  name       = "@NAME@-database"
  subnet_ids = aws_subnet.database[*].id
}

resource "aws_db_parameter_group" "main" {
  name   = "@NAME@-database"
  family = "postgres17"

  parameter {
    name  = "rds.force_ssl"
    value = "1"
  }
}

resource "aws_db_instance" "main" {
  identifier                  = "@NAME@"
  engine                      = "postgres"
  engine_version              = "17"
  instance_class              = var.database_class
  allocated_storage           = 20
  max_allocated_storage       = 100
  storage_type                = "gp3"
  storage_encrypted           = true
  db_name                     = "app"
  username                    = "app"
  manage_master_user_password = true
  db_subnet_group_name        = aws_db_subnet_group.main.name
  parameter_group_name        = aws_db_parameter_group.main.name
  vpc_security_group_ids      = [aws_security_group.database.id]
  publicly_accessible         = false
  backup_retention_period     = 7
  deletion_protection         = true
  skip_final_snapshot         = false
  final_snapshot_identifier   = "@NAME@-last"
}

# The certificates that the database's own leads to, as PEM. They are public.
data "http" "roots" {
  url = "https://truststore.pki.rds.amazonaws.com/${var.region}/${var.region}-bundle.pem"

  lifecycle {
    postcondition {
      condition     = self.status_code == 200
      error_message = "AWS has no certificates for this region"
    }
  }
}

resource "aws_s3_bucket" "files" {
  bucket        = "${data.aws_caller_identity.current.account_id}-@NAME@-files"
  force_destroy = false
}

resource "aws_s3_bucket_public_access_block" "files" {
  bucket                  = aws_s3_bucket.files.id
  block_public_acls       = true
  block_public_policy     = true
  ignore_public_acls      = true
  restrict_public_buckets = true
}

# The role that the server runs as: its bucket and its password, nothing else.
resource "aws_iam_role" "server" {
  name = "@NAME@-server"
  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [{
      Effect    = "Allow"
      Action    = "sts:AssumeRole"
      Principal = { Service = "ecs-tasks.amazonaws.com" }
    }]
  })
}

resource "aws_iam_role_policy" "server" {
  name = "server"
  role = aws_iam_role.server.id
  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect   = "Allow"
        Action   = ["s3:GetObject", "s3:PutObject", "s3:DeleteObject"]
        Resource = "${aws_s3_bucket.files.arn}/*"
      },
      {
        Effect   = "Allow"
        Action   = "s3:ListBucket"
        Resource = aws_s3_bucket.files.arn
      },
      {
        Effect   = "Allow"
        Action   = "secretsmanager:GetSecretValue"
        Resource = aws_db_instance.main.master_user_secret[0].secret_arn
      },
    ]
  })
}

# The two roles that ECS needs, each with only the policy that AWS keeps for it.
resource "aws_iam_role" "execution" {
  name = "@NAME@-execution"
  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [{
      Effect    = "Allow"
      Action    = "sts:AssumeRole"
      Principal = { Service = "ecs-tasks.amazonaws.com" }
    }]
  })
}

resource "aws_iam_role_policy_attachment" "execution" {
  role       = aws_iam_role.execution.name
  policy_arn = "arn:aws:iam::aws:policy/service-role/AmazonECSTaskExecutionRolePolicy"
}

resource "aws_iam_role" "infrastructure" {
  name = "@NAME@-infrastructure"
  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [{
      Effect    = "Allow"
      Action    = "sts:AssumeRole"
      Principal = { Service = "ecs.amazonaws.com" }
    }]
  })
}

resource "aws_iam_role_policy_attachment" "infrastructure" {
  role       = aws_iam_role.infrastructure.name
  policy_arn = "arn:aws:iam::aws:policy/service-role/AmazonECSInfrastructureRoleforExpressGatewayServices"
}

resource "aws_ecs_express_gateway_service" "server" {
  service_name            = "@NAME@"
  execution_role_arn      = aws_iam_role.execution.arn
  infrastructure_role_arn = aws_iam_role.infrastructure.arn
  task_role_arn           = aws_iam_role.server.arn
  cpu                     = "@CPU@"
  memory                  = "@MEMORY@"
  health_check_path       = "@HEALTH@"
  depends_on = [
    aws_iam_role_policy.server,
    aws_iam_role_policy_attachment.execution,
    aws_iam_role_policy_attachment.infrastructure,
    aws_route_table_association.server,
  ]

  network_configuration = [{
    subnets         = aws_subnet.server[*].id
    security_groups = [aws_security_group.server.id]
  }]

  scaling_target = [{
    auto_scaling_metric       = "AVERAGE_CPU"
    auto_scaling_target_value = 60
    min_task_count            = @MIN@
    max_task_count            = @MAX@
  }]

  primary_container {
    image          = "@IMAGE@"
    container_port = @PORT@

    environment {
      name  = "PORT"
      value = "@PORT@"
    }
    environment {
      name  = "AWS_REGION"
      value = var.region
    }
    environment {
      name  = "DATABASE_HOST"
      value = aws_db_instance.main.address
    }
    environment {
      name  = "DATABASE_ROOTS"
      value = data.http.roots.response_body
    }
    environment {
      name  = "DATABASE_NAME"
      value = aws_db_instance.main.db_name
    }
    environment {
      name  = "DATABASE_USER"
      value = aws_db_instance.main.username
    }
    # The name of the password, not the password.
    environment {
      name  = "DATABASE_PASSWORD_SECRET"
      value = aws_db_instance.main.master_user_secret[0].secret_arn
    }
    environment {
      name  = "BUCKET"
      value = aws_s3_bucket.files.bucket
    }
  }
}

output "address" {
  value = aws_ecs_express_gateway_service.server.ingress_paths[0].endpoint
}
"#;
