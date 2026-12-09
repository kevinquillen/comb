<?php

declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Util\Standards;

/**
 * Observe Config's standard selection on disposable fixture trees.
 *
 * The adapter supplies resolved values or separated raw standard options, using
 * temporary Config data. Raw-option cases also verify the supplied installed-name
 * catalog against Standards. Selected absolute paths are fixture-relative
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
        $roots = array_map(static fn($p) => $base . '/' . $p, $case['catalog_roots'] ?? []);
        $settings->setConfigData('installed_paths', $roots === [] ? null : implode(',', $roots), true);
        $settings->setConfigData('default_standard', implode(',', $case['defaults']), true);
        $args = $case['explicit'] === null ? ['--'] : ['--standard=' . implode(',', $case['explicit'])];
        if (array_key_exists('standard_options', $case)) {
            $args = array_map(static fn($arg) => str_replace('@CASE@', $base, $arg), $case['standard_options']);
            if ($args === []) {
                $args = ['--'];
            }
        }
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
        $result = ['id' => $case['id'], 'standards' => $standards];
        if (array_key_exists('standard_options', $case) || array_key_exists('catalog_roots', $case)) {
            $result['installed_names'] = array_values(Standards::getInstalledStandards($case['include_generic'] ?? false));
        }
        $results[] = $result;
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}

observeDiscovery($argv[1], $argv[2]);
