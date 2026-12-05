# cub: recon text dump -> target_profile dict. Pure function, no I/O.
import re

def parse_recon_text(text_dump: str) -> dict:
    """Extracts facts from the raw recon text."""
    profile = {
        "os": "Unknown",
        "loggers": [],
        "remote_forwarding": False,
        "shell": "Unknown",
        "fim_installed": False
    }
    
    # Simple regex matching (can be expanded later)
    if "Ubuntu" in text_dump or "Debian" in text_dump:
        profile["os"] = "Debian-based Linux"
    elif "CentOS" in text_dump or "Red Hat" in text_dump:
        profile["os"] = "RHEL-based Linux"
        
    if "auditd" in text_dump:
        profile["loggers"].append("auditd")
    if "rsyslog" in text_dump or "syslog-ng" in text_dump:
        profile["loggers"].append("rsyslog/syslog-ng")
    if "osquery" in text_dump:
        profile["loggers"].append("osquery")
        
    # Check for remote forwarding indicators
    if "action(type=\"omfwd\"" in text_dump or "@@" in text_dump:
        profile["remote_forwarding"] = True
        
    # Check for FIM tools
    if "aide" in text_dump or "wazuh-agent" in text_dump or "tripwire" in text_dump:
        profile["fim_installed"] = True
        
    return profile