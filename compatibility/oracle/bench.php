<?php

declare(strict_types=1);

$root = '/work/.upstream/PHP_CodeSniffer';
$workers = filter_var($argv[1] ?? '', FILTER_VALIDATE_INT, ['options' => ['min_range' => 1, 'max_range' => 64]]);
$runs = filter_var($argv[2] ?? '', FILTER_VALIDATE_INT, ['options' => ['min_range' => 15, 'max_range' => 1000]]);
if ($workers === false || $runs === false) {
    throw new InvalidArgumentException('Expected workers in 1..=64 and runs in 15..=1000');
}
$manifest = json_decode(file_get_contents('/work/compatibility/manifest.json'), true, flags: JSON_THROW_ON_ERROR);
$corpus = json_decode(file_get_contents('/work/benchmarks/corpora/phpcs-source.json'), true, flags: JSON_THROW_ON_ERROR);
if ($corpus['commit'] !== $manifest['upstream']['commit']) {
    throw new RuntimeException('Corpus and manifest revisions differ');
}
$files = [];
foreach ($manifest['inventory']['features'] as $feature) {
    $path = $feature['upstream_source'];
    if (str_ends_with($path, '.php') && ($path === 'autoload.php' || str_starts_with($path, 'src/'))) {
        $files[$path] = ['sha256' => hash_file('sha256', $root . '/' . $path), 'bytes' => filesize($root . '/' . $path)];
    }
}
ksort($files, SORT_STRING);
if ($files === []) {
    throw new RuntimeException('Empty benchmark corpus');
}
$command = [
    PHP_BINARY, $root . '/bin/phpcs', '-q', '--no-cache', '--no-colors', '--standard=PSR12',
    '--parallel=' . $workers, '--report=json', '--basepath=' . $root,
    ...array_keys($files),
];
$samples = [];
$reference = null;
$referenceStdout = null;
$referenceStderr = null;
for ($index = 0; $index < $runs + 3; $index++) {
    $stdoutPath = tempnam(sys_get_temp_dir(), 'comb-bench-stdout-');
    $stderrPath = tempnam(sys_get_temp_dir(), 'comb-bench-stderr-');
    $started = hrtime(true);
    $process = proc_open($command, [
        0 => ['file', '/dev/null', 'r'],
        1 => ['file', $stdoutPath, 'w'],
        2 => ['file', $stderrPath, 'w'],
    ], $pipes, $root);
    if ($process === false) {
        throw new RuntimeException('Could not start benchmark child');
    }
    $exitCode = proc_close($process);
    $wallNs = hrtime(true) - $started;
    $stdout = file_get_contents($stdoutPath);
    $stderr = file_get_contents($stderrPath);
    unlink($stdoutPath);
    unlink($stderrPath);
    $report = json_decode($stdout, true, flags: JSON_THROW_ON_ERROR);
    if (!isset($report['totals'], $report['files']) || !in_array($exitCode, [0, 1, 2, 3], true)) {
        throw new RuntimeException('Benchmark child did not produce a PHPCS report');
    }
    $reportedPaths = array_keys($report['files']);
    sort($reportedPaths, SORT_STRING);
    if ($reportedPaths !== array_keys($files)) {
        throw new RuntimeException('Benchmark report does not cover the exact corpus file list');
    }
    $identity = ['exit_code' => $exitCode, 'stdout_sha256' => hash('sha256', $stdout), 'stderr_sha256' => hash('sha256', $stderr)];
    if ($reference !== null && $reference !== $identity) {
        echo json_encode([
            'status' => 'failed',
            'reason' => 'Oracle output changed between benchmark samples',
            'samples' => $samples,
            'reference_stdout_base64' => base64_encode($referenceStdout),
            'reference_stderr_base64' => base64_encode($referenceStderr),
            'actual_stdout_base64' => base64_encode($stdout),
            'actual_stderr_base64' => base64_encode($stderr),
            'actual' => ['index' => $index, 'wall_ns' => $wallNs, ...$identity],
        ], JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
        exit(1);
    }
    $reference ??= $identity;
    $referenceStdout ??= $stdout;
    $referenceStderr ??= $stderr;
    $samples[] = ['index' => $index, 'warmup' => $index < 3, 'wall_ns' => $wallNs, ...$identity];
}
echo json_encode([
    'schema_version' => 1,
    'mode' => 'oracle-only',
    'corpus' => $corpus,
    'argv' => $command,
    'cwd' => $root,
    'workers' => $workers,
    'php_version' => PHP_VERSION,
    'extensions' => get_loaded_extensions(),
    'php_ini' => ['memory_limit' => ini_get('memory_limit'), 'error_reporting' => ini_get('error_reporting'), 'opcache.enable_cli' => ini_get('opcache.enable_cli'), 'pcre.jit' => ini_get('pcre.jit')],
    'clock' => 'PHP hrtime(true), monotonic nanoseconds, before child spawn through exit and output file close',
    'cpu_user_ns' => null,
    'cpu_system_ns' => null,
    'peak_rss_bytes' => null,
    'unavailable_metrics' => 'No validated process-tree CPU or RSS collector is implemented.',
    'files' => $files,
    'file_count' => count($files),
    'bytes' => array_sum(array_column($files, 'bytes')),
    'samples' => $samples,
    'reference_stdout_base64' => base64_encode($stdout),
    'reference_stderr_base64' => base64_encode($stderr),
    'native_parity' => 'blocked: no native analyzer',
    'speedup' => null,
], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
