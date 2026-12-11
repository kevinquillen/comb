<?php
declare(strict_types=1);

/** Run unchanged Config from a disposable installation, preserving Runner routing. */
function childConfigCommand(string $mode, string $id, int $step): never
{
    $suite = json_decode(file_get_contents('/work/fixtures/config-commands/cases.json'), true, flags: JSON_THROW_ON_ERROR);
    $case = array_values(array_filter($suite['cases'], static fn($case) => $case['id'] === $id))[0];
    require '/fixtures/' . $mode . '/' . $id . '/src/Config.php';
    if ($case['installed_catalog'] ?? false) { require '/fixtures/' . $mode . '/' . $id . '/src/Util/Standards.php'; }
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    $_SERVER['argv'] = array_merge([$mode], $case['steps'][$step]);
    $runner = new PHP_CodeSniffer\Runner();
    exit($mode === 'phpcs' ? $runner->runPHPCS() : $runner->runPHPCBF());
}
if (isset($argv[2])) { childConfigCommand($argv[1], $argv[2], (int) $argv[3]); }

/** Observe stdout/stderr/status and exact config bytes after each trusted command. */
function observeConfigCommands(string $mode): void
{
    $suite = json_decode(file_get_contents('/work/fixtures/config-commands/cases.json'), true, flags: JSON_THROW_ON_ERROR);
    $results = [];
    foreach ($suite['cases'] as $case) {
        $base = '/fixtures/' . $mode . '/' . $case['id'];
        foreach ($case['steps'] as $step => $_args) {
            $pipes = [];
            $child = proc_open([PHP_BINARY,__FILE__,$mode,$case['id'],(string)$step],
                [0=>['file','/dev/null','r'],1=>['pipe','w'],2=>['pipe','w']],$pipes,$base);
            if (!is_resource($child)) { throw new RuntimeException('Cannot start Config command'); }
            $stdout = stream_get_contents($pipes[1]); $stderr = stream_get_contents($pipes[2]);
            fclose($pipes[1]); fclose($pipes[2]); $status = proc_close($child);
            $path = $base . '/CodeSniffer.conf';
            $results[] = ['id'=>$case['id'].'/'.$step, 'stdout'=>bin2hex(str_replace($base,'@CASE@',$stdout)),
                'stderr'=>bin2hex(str_replace($base,'@CASE@',$stderr)), 'code'=>$status,
                'file'=>is_file($path)?bin2hex(file_get_contents($path)):null];
        }
    }
    echo json_encode($results,JSON_PRETTY_PRINT|JSON_THROW_ON_ERROR),"\n";
}
observeConfigCommands($argv[1]);
