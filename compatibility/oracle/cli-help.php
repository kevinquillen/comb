<?php

declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Util\Help;

/**
 * Export the pinned help definitions in their original category/option order.
 *
 * Selection follows Config::printPHPCSUsage/printPHPCBFUsage. This development
 * adapter runs only against the verified oracle and does not analyze user code.
 */
function exportHelpDefinitions(): void
{
    define('PHP_CODESNIFFER_CBF', false);
    define('PHP_CODESNIFFER_VERBOSITY', 0);
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    $config = new Config(['--standard=PSR12']);
    $config->restoreDefaults();
    $commands = [];
    foreach (['phpcs', 'phpcbf'] as $command) {
        $long = Help::DEFAULT_LONG_OPTIONS;
        $short = Help::DEFAULT_SHORT_OPTIONS;
        if ($command === 'phpcs') {
            $long = array_merge($long, ['cache', 'no-cache', 'report', 'report-file', 'report-report', 'config-explain', 'config-set', 'config-delete', 'config-show', 'generator']);
            $short .= 'aems';
        } else {
            $long[] = 'suffix';
        }
        $help = new Help($config, $long, $short);
        $categories = (new ReflectionProperty(Help::class, 'activeOptions'))->getValue($help);
        $commands[$command] = [];
        foreach ($categories as $name => $options) {
            $commands[$command][] = ['name' => $name, 'options' => array_values($options)];
        }
    }
    echo json_encode([
        'upstream_commit' => 'bbdc3d0532623e21838b7041a4364383a8126f96',
        'version' => Config::VERSION,
        'stability' => Config::STABILITY,
        'commands' => $commands,
    ], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
}

exportHelpDefinitions();
