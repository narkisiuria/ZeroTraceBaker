# cub: Linux recon. READ-ONLY. Nothing here modifies the target.

echo "=== OS INFO ==="
uname -a
cat /etc/os-release 2>/dev/null | grep -E "^(NAME|VERSION)="

echo "=== LOGGING DAEMONS ==="
ps aux | grep -E "auditd|rsyslog|syslog-ng|journald|osquery|falco" | grep -v grep

echo "=== AUDITD CONFIG ==="
cat /etc/audit/auditd.conf 2>/dev/null | grep -E "^(log_file|max_log_file|num_logs|space_left_action|admin_space_left_action|disk_full_action)"

echo "=== REMOTE FORWARDING ==="
# Check if rsyslog or journald is sending logs off-host
grep -E "^\*\.\*|^action" /etc/rsyslog.conf 2>/dev/null | grep -v "^#"
grep -E "^ForwardToSyslog|^ForwardToConsole" /etc/systemd/journald.conf 2>/dev/null

echo "=== SHELL ENVIRONMENT ==="
echo "SHELL: $SHELL"
echo "HISTFILE: $HISTFILE"
echo "HISTSIZE: $HISTSIZE"

echo "=== FILE INTEGRITY MONITORING ==="
# Check for AIDE, Wazuh, Tripwire
which aide wazuh-agent tripwire 2>/dev/null