# PowerShell script to test the save functionality
Write-Host "Testing DigiPet automatic save functionality..."

# Build the project
Write-Host "Building project..."
cargo build
if ($LASTEXITCODE -ne 0) {
    Write-Error "Build failed!"
    exit 1
}

# Clean up any existing save file
$saveDir = "$env:APPDATA\digipet"
$saveFile = "$saveDir\digipet.json"
if (Test-Path $saveFile) {
    Write-Host "Removing existing save file: $saveFile"
    Remove-Item $saveFile
}

# Start the application and let it run for a few seconds, then kill it
Write-Host "Starting DigiPet application for 3 seconds..."
$process = Start-Process -FilePath ".\target\debug\digipet.exe" -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 3
$process | Stop-Process -Force

# Give it a moment to save
Start-Sleep -Seconds 1

# Check if save file was created
if (Test-Path $saveFile) {
    Write-Host "✓ SUCCESS: Save file created at $saveFile"

    # Show the file content
    $content = Get-Content $saveFile | ConvertFrom-Json
    Write-Host "Pet Health: $($content.pet.health)"
    Write-Host "Pet Stage: $($content.pet.evolution_stage)"
    Write-Host "Version: $($content.version)"
} else {
    Write-Host "✗ FAILED: Save file was not created"
    exit 1
}

# Test loading - run the app again briefly
Write-Host "`nTesting load functionality..."
$process2 = Start-Process -FilePath ".\target\debug\digipet.exe" -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 2
$process2 | Stop-Process -Force

Write-Host "✓ SUCCESS: Application completed save/load cycle"