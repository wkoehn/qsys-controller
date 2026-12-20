# Read-only Q-SYS Designer bench test. No Core credentials or control writes.
[CmdletBinding()]
param(
    [string]$Designer = '127.0.0.1',
    [ValidateRange(1, 65535)][int]$Port = 1710,
    [switch]$Controls,
    [switch]$Watch
)

$ErrorActionPreference = 'Stop'
$client = [System.Net.Sockets.TcpClient]::new()

function Invoke-QrcRead {
    param([int]$Id, [string]$Method, $Params)

    $request = @{ jsonrpc = '2.0'; id = $Id; method = $Method; params = $Params }
    $bytes = [Text.Encoding]::UTF8.GetBytes((ConvertTo-Json $request -Compress) + [char]0)
    $stream.Write($bytes, 0, $bytes.Length)

    # A notification such as EngineStatus can precede the reply, even in the same packet.
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $frame = [Collections.Generic.List[byte]]::new()
    while ($clock.ElapsedMilliseconds -lt 5000) {
        $b = $stream.ReadByte()
        if ($b -lt 0) { throw 'QRC connection closed. Is Designer still emulating?' }
        if ($b -ne 0) {
            if ($frame.Count -ge 16384) { throw 'QRC frame exceeded 16 KiB.' }
            $frame.Add([byte]$b)
            continue
        }
        if (!$frame.Count) { continue }
        $reply = [Text.Encoding]::UTF8.GetString($frame.ToArray()) | ConvertFrom-Json
        $frame.Clear()
        if ($reply.id -ne $Id) { continue }
        if ($reply.error) { throw "$Method failed ($($reply.error.code)) $($reply.error.message)" }
        if ($null -eq $reply.result) { throw "Missing result from $Method." }
        return $reply.result
    }
    throw "Timed out waiting for $Method."
}

try {
    if (!$client.ConnectAsync($Designer, $Port).Wait(4000)) { throw 'TCP connection timed out.' }
    $stream = $client.GetStream()
    $stream.ReadTimeout = 5000
    $stream.WriteTimeout = 5000
    $status = Invoke-QrcRead 1 'StatusGet' 0
    if ($status.IsEmulator -ne $true) { throw 'Expected Designer emulation. Stopping here.' }
    Write-Host "QRC emulator at ${Designer}:$Port  $($status.DesignName)  $($status.State)"
    if ($Controls -or $Watch) {
        $names = @('CryRoomGain', 'CryRoomMute')
        $id = 1
        $previous = ''
        do {
            $id++
            $values = @(Invoke-QrcRead $id 'Control.Get' $names)
            foreach ($name in $names) {
                $item = $values | Where-Object { $_.Name -ceq $name }
                if ($null -eq $item.Value) { throw "Check the Named Control '$name' in Designer." }
            }
            $line = ($values | ForEach-Object { "$($_.Name)=$($_.Value) $($_.String)" }) -join '  '
            if ($line -ne $previous) { Write-Host $line; $previous = $line }
            if ($Watch) { Start-Sleep -Milliseconds 500 }
        } while ($Watch)
    }
} catch {
    $reason = $_.Exception.GetBaseException().Message
    [Console]::Error.WriteLine("QRC test at ${Designer}:$Port failed. Check F6 in Designer. $reason")
    exit 1
} finally {
    $client.Dispose()
}
