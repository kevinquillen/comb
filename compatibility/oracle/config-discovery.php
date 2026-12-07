<?php

declare(strict_types=1);

use PHP_CodeSniffer\Config;

/**
 * Observe Config's standard selection on disposable fixture trees.
 *
 * The adapter supplies already resolved defaults/explicit standards, using only
 * temporary Config data. Selected project paths are expressed as fixture-relative
 * identities, not CLI output. XML and sniff execution are outside this probe.
 */
function observeDiscovery(string $suitePath, string $workspace): void
{
    define('PHP_CODESNIFFER_CBF', false);
    define('PHP_CODESNIFFER_VERBOSITY', 0);
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    $suite = json_decode(file_get_contents($suitePath), true, flags: JSON_THROW_ON_ERROR);
    $settings = new Config(['--standard=PSR12']);
    $results = [];
    foreach ($suite['cases'] as $case) {
        $base = $workspace . '/' . $case['id'];
        if (chdir($base . '/' . $case['cwd']) === false) {
            throw new RuntimeException('Cannot enter fixture working directory');
        }
        $settings->setConfigData('default_standard', implode(',', $case['defaults']), true);
        $args = $case['explicit'] === null ? ['--'] : ['--standard=' . implode(',', $case['explicit'])];
        $config = new Config($args);
        $standards = [];
        foreach ($config->standards as $standard) {
            if (str_starts_with($standard, $base . '/')) {
                $standards[] = ['path' => substr($standard, strlen($base) + 1)];
            } elseif (str_starts_with($standard, '/')) {
                throw new RuntimeException('Discovery escaped the fixture tree: ' . $standard);
            } else {
                $standards[] = ['name' => $standard];
            }
        }
        $results[] = ['id' => $case['id'], 'standards' => $standards];
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}

observeDiscovery($argv[1], $argv[2]);
