terraform {
  required_version = ">= 1.0"
  required_providers {
    coder = {
      source  = "coder/coder"
      version = ">= 2.0"
    }
  }
}

variable "agent_id" {
  type        = string
  description = "The ID of a Coder agent."
}

variable "flash_version" {
  type        = string
  default     = "0.1.0"
  description = "Flash GitHub release version to install."
}

resource "coder_script" "flash" {
  agent_id     = var.agent_id
  display_name = "Install Flash Safety Kernel & MCP"
  icon         = "https://elkholy90.github.io/flash/favicon.svg"
  run_on_start = true
  script       = <<-EOT
    #!/bin/sh
    set -eu
    curl -fsSL "https://raw.githubusercontent.com/elkholy90/flash/v${var.flash_version}/scripts/install.sh" | FLASH_VERSION="${var.flash_version}" sh
  EOT
}
