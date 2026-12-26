locals {
  region = "eu-central-1"

  tags = {
    project     = "paper-site"
    environment = "prod"
    managed_by  = "terraform"
  }

  dist_dir = "${path.module}/../dist"
  mime_types = {
    html = "text/html"
    css  = "text/css"
    js   = "application/javascript"
    wasm = "application/wasm"
    json = "application/json"
    svg  = "image/svg+xml"
    png  = "image/png"
    jpg  = "image/jpeg"
    pdf  = "application/pdf"
    ico  = "image/x-icon"
  }
}
