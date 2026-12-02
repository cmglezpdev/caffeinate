# Install the latest Caffeinate release on Windows.
# A function, so that iex does not change the settings of the shell that runs it.
function Install-Caffeinate {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $release = Invoke-RestMethod 'https://api.github.com/repos/cmglezpdev/caffeinate/releases/latest'
    $asset = $release.assets | Where-Object name -Like '*_x64_en-US.msi'
    if (-not $asset) { throw 'The latest release has no Windows installer.' }

    $msi = Join-Path ([IO.Path]::GetTempPath()) $asset.name
    Write-Host "Downloading Caffeinate $($release.tag_name)"
    try {
        Invoke-WebRequest $asset.browser_download_url -OutFile $msi -UseBasicParsing
        $process = Start-Process msiexec -ArgumentList '/i', "`"$msi`"", '/passive', '/norestart' -Wait -PassThru
        # 3010 means that Windows needs a restart to finish.
        if ($process.ExitCode -notin 0, 3010) { throw "The installer failed with code $($process.ExitCode)." }
    } finally {
        Remove-Item $msi -ErrorAction SilentlyContinue
    }
    Write-Host 'Installed Caffeinate. Open it from the Start menu.'
}

Install-Caffeinate
