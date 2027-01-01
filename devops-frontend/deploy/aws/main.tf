# <app> - AWS S3 + CloudFront recipe.
#
# SKETCH ONLY (PLAYBOOK_DEVOPS_FRONTEND 4.4, Appendix C): the provider
# versions, the account ids and the CloudFront Function source are
# placeholders. No terraform binary runs in this kit's gate, so this file
# can drift from real AWS behaviour silently - pin the provider versions
# and the function source when you adopt it.
#
# Shape:
#   - a PRIVATE bucket (public access blocked, encrypted, versioned);
#   - CloudFront with Origin Access Control (no bucket website endpoint);
#   - the active release selected by the origin path, so switching is an
#     IaC apply and rollback is an IaC apply back;
#   - a response-headers policy carrying the security headers;
#   - two cache policies: immutable for assets/*, revalidate for the
#     entrypoints;
#   - a viewer-request CloudFront Function for the SPA rewrite;
#   - a WAF association.

terraform {
  required_version = ">= 1.6.0"

  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0" # placeholder: pin the version you test against
    }
  }
}

variable "aws_region" {
  description = "Region hosting the bucket and the distribution."
  type        = string
  default     = "us-east-1"
}

variable "bucket_name" {
  description = "Name of the private bucket holding the releases."
  type        = string
}

variable "release_version" {
  description = "The active release, e.g. 1.9.0+abc1234. Rollback = change this value and re-apply."
  type        = string
  default     = "0.0.0+0000000"
}

variable "domain_name" {
  description = "Public hostname of the SPA."
  type        = string
  default     = "app.example.com"
}

resource "aws_s3_bucket" "site" {
  bucket = var.bucket_name
}

resource "aws_s3_bucket_public_access_block" "site" {
  bucket                  = aws_s3_bucket.site.id
  block_public_acls       = true
  block_public_policy     = true
  ignore_public_acls      = true
  restrict_public_buckets = true
}

resource "aws_s3_bucket_server_side_encryption_configuration" "site" {
  bucket = aws_s3_bucket.site.id

  rule {
    apply_server_side_encryption_by_default {
      sse_algorithm = "AES256"
    }
  }
}

resource "aws_s3_bucket_versioning" "site" {
  bucket = aws_s3_bucket.site.id

  versioning_configuration {
    status = "Enabled"
  }
}

# The release layout: s3://<bucket>/releases/<version>/...
# The key is relative to the release prefix: the distribution's origin_path
# already carries /releases/<version>, so a prefixed key would look for
# releases/<version>/releases/<version>/<file> and 404.
resource "aws_s3_object" "release" {
  for_each = fileset("${path.module}/../../dist", "**")

  bucket = aws_s3_bucket.site.id
  key    = each.value
  source = "${path.module}/../../dist/${each.value}"
  etag   = filemd5("${path.module}/../../dist/${each.value}")
}

data "aws_cloudfront_origin_access_control" "site" {
  name = "${var.bucket_name}-oac"

  origin_access_control_origin_config {
    origin_access_control_origin_type = "s3"
  }
}

resource "aws_cloudfront_distribution" "site" {
  enabled = true
  comment = "SPA distribution for ${var.domain_name}"

  origin {
    domain_name = aws_s3_bucket.site.bucket_regional_domain_name
    origin_id   = "s3-${aws_s3_bucket.site.id}"
    origin_path = "/releases/${var.release_version}"

    origin_access_control_id = data.aws_cloudfront_origin_access_control.site.id
  }

  # The default behavior is the REVALIDATE policy: everything that is not a
  # hashed asset is checked against the origin on every navigation.
  default_cache_behavior {
    target_origin_id       = "s3-${aws_s3_bucket.site.id}"
    viewer_protocol_policy = "redirect-to-https"
    allowed_methods        = ["GET", "HEAD", "OPTIONS"]
    cached_methods         = ["GET", "HEAD"]
    compress               = true

    cache_policy_id             = aws_cloudfront_cache_policy.entrypoints.id
    response_headers_policy_id = aws_cloudfront_response_headers_policy.site.id
    function_association {
      event_type   = "viewer-request"
      function_arn = aws_cloudfront_function.spa_rewrite.arn
    }
  }

  # The hashed assets: immutable for a year. They are never purged, so a
  # tab left open on an older shell still finds its chunks.
  ordered_cache_behavior {
    path_pattern           = "/assets/*"
    target_origin_id       = "s3-${aws_s3_bucket.site.id}"
    viewer_protocol_policy = "redirect-to-https"
    allowed_methods        = ["GET", "HEAD", "OPTIONS"]
    cached_methods         = ["GET", "HEAD"]
    compress               = true

    cache_policy_id             = aws_cloudfront_cache_policy.assets.id
    response_headers_policy_id = aws_cloudfront_response_headers_policy.site.id
  }

  # The entrypoints (index.html, config.json, version.json) are revalidated
  # on every navigation; the hashed assets are immutable.
  ordered_cache_behavior {
    path_pattern           = "/index.html"
    target_origin_id       = "s3-${aws_s3_bucket.site.id}"
    viewer_protocol_policy = "redirect-to-https"
    allowed_methods        = ["GET", "HEAD", "OPTIONS"]
    cached_methods         = ["GET", "HEAD"]
    compress               = true

    cache_policy_id             = aws_cloudfront_cache_policy.entrypoints.id
    response_headers_policy_id = aws_cloudfront_response_headers_policy.site.id
  }

  ordered_cache_behavior {
    path_pattern           = "/config.json"
    target_origin_id       = "s3-${aws_s3_bucket.site.id}"
    viewer_protocol_policy = "redirect-to-https"
    allowed_methods        = ["GET", "HEAD", "OPTIONS"]
    cached_methods         = ["GET", "HEAD"]
    compress               = true

    cache_policy_id             = aws_cloudfront_cache_policy.entrypoints.id
    response_headers_policy_id = aws_cloudfront_response_headers_policy.site.id
  }

  ordered_cache_behavior {
    path_pattern           = "/version.json"
    target_origin_id       = "s3-${aws_s3_bucket.site.id}"
    viewer_protocol_policy = "redirect-to-https"
    allowed_methods        = ["GET", "HEAD", "OPTIONS"]
    cached_methods         = ["GET", "HEAD"]
    compress               = true

    cache_policy_id             = aws_cloudfront_cache_policy.entrypoints.id
    response_headers_policy_id = aws_cloudfront_response_headers_policy.site.id
  }

  restrictions {
    geo_restriction {
      restriction_type = "none"
    }
  }

  viewer_certificate {
    cloudfront_default_certificate = true
  }

  web_acl_id = aws_wafv2_web_acl.site.arn
}

# assets/* : immutable, one year.
resource "aws_cloudfront_cache_policy" "assets" {
  name        = "${var.bucket_name}-assets"
  min_ttl     = 0
  default_ttl = 31536000
  max_ttl     = 31536000

  parameters_in_cache_key_and_forwarded_to_origin {
    enable_accept_encoding_brotli = true
    enable_accept_encoding_gzip   = true

    cookies_config {
      cookie_behavior = "none"
    }

    headers_config {
      header_behavior = "none"
    }

    query_strings_config {
      query_string_behavior = "none"
    }
  }
}

# The entrypoints: revalidated on every navigation.
resource "aws_cloudfront_cache_policy" "entrypoints" {
  name        = "${var.bucket_name}-entrypoints"
  min_ttl     = 0
  default_ttl = 0
  max_ttl     = 0

  parameters_in_cache_key_and_forwarded_to_origin {
    enable_accept_encoding_brotli = true
    enable_accept_encoding_gzip   = true

    cookies_config {
      cookie_behavior = "none"
    }

    headers_config {
      header_behavior = "none"
    }

    query_strings_config {
      query_string_behavior = "none"
    }
  }
}

resource "aws_cloudfront_response_headers_policy" "site" {
  name = "${var.bucket_name}-headers"

  security_headers_config {
    content_type_options {
      override = true
    }
    strict_transport_security {
      access_control_max_age_sec = 31536000
      include_subdomains         = true
    }
    referrer_policy {
      referrer_policy = "strict-origin-when-cross-origin"
    }
    xss_protection {
      mode_block = true
      protection = "1; mode=block"
    }
    frame_options {
      frame_option = "DENY"
      override     = true
    }
  }
}

# The SPA rewrite: an unknown path WITHOUT a file extension returns
# index.html. A path WITH an extension is a real 404 - a blanket rewrite
# would hide broken asset links.
resource "aws_cloudfront_function" "spa_rewrite" {
  name    = "${var.bucket_name}-spa-rewrite"
  runtime = "cloudfront-js-2.0"

  code = <<-JS
    function handler(event) {
      var request = event.request;
      var uri = request.uri;
      if (uri === "/") {
        request.uri = "/index.html";
        return request;
      }
      if (/\.[a-zA-Z0-9]+$/.test(uri)) {
        return request; // a real file: let the origin answer 404
      }
      if (uri.startsWith("/api/")) {
        return request; // never fall back on API paths
      }
      request.uri = "/index.html";
      return request;
    }
  JS
}

resource "aws_wafv2_web_acl" "site" {
  name  = "${var.bucket_name}-acl"
  scope = "CLOUDFRONT"

  default_action {
    allow {}
  }

  visibility_config {
    cloudwatch_metrics_enabled = true
    metric_name                = "${var.bucket_name}-acl"
    sampled_requests_enabled   = true
  }

  rule {
    name     = "aws-managed-common-rules"
    priority = 0

    override_action {
      none {}
    }

    statement {
      managed_rule_group_statement {
        name        = "AWSManagedRulesCommonRuleSet"
        vendor_name = "AWS"
      }
    }

    visibility_config {
      cloudwatch_metrics_enabled = true
      metric_name                = "${var.bucket_name}-common"
      sampled_requests_enabled   = true
    }
  }
}
