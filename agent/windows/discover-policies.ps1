# Pack Guardian - Windows Policy Discovery
# Read-only discovery. This script does not change Windows, browser, firewall,
# proxy, hosts, or third-party security settings.

$ErrorActionPreference = 'SilentlyContinue'

function Get-RegistryPolicyKeys {
    param([string[]]$Paths)
    $items = @()
    foreach ($path in $Paths) {
        if (Test-Path $path) {
            $props = Get-ItemProperty -Path $path
            $items += [pscustomobject]@{
                Path = $path
                Values = ($props.PSObject.Properties | Where-Object { $_.Name -notmatch '^PS' } |
                    ForEach-Object { @{ Name = $_.Name; Value = $_.Value } })
            }
        }
    }
    return $items
}

$chrome = Get-RegistryPolicyKeys @(
    'HKLM:\SOFTWARE\Policies\Google\Chrome',
    'HKCU:\SOFTWARE\Policies\Google\Chrome'
)

$edge = Get-RegistryPolicyKeys @(
    'HKLM:\SOFTWARE\Policies\Microsoft\Edge',
    'HKCU:\SOFTWARE\Policies\Microsoft\Edge'
)

$firewall = Get-NetFirewallProfile | Select-Object Name, Enabled, DefaultInboundAction, DefaultOutboundAction
$proxy = netsh winhttp show proxy | Out-String
$hostsPath = Join-Path $env:SystemRoot 'System32\drivers\etc\hosts'
$hostsEntries = @()
if (Test-Path $hostsPath) {
    $hostsEntries = Get-Content $hostsPath | Where-Object { $_ -and $_ -notmatch '^\s*#' }
}

[pscustomobject]@{
    schemaVersion = 1
    collectedAt = (Get-Date).ToUniversalTime().ToString('o')
    machine = [pscustomobject]@{
        platform = 'windows'
        architecture = $env:PROCESSOR_ARCHITECTURE
        version = [Environment]::OSVersion.VersionString
    }
    browserPolicies = [pscustomobject]@{
        chrome = $chrome
        edge = $edge
    }
    firewallProfiles = $firewall
    winHttpProxy = $proxy.Trim()
    hostsEntries = $hostsEntries
    readOnly = $true
    notes = @(
        'Discovery only: no settings were modified.',
        'External administrator policies should be respected.'
    )
} | ConvertTo-Json -Depth 8
