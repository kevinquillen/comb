<?php
declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Ruleset;
use PHP_CodeSniffer\Util\MessageCollector;
use PHP_CodeSniffer\Util\Standards;

/**
 * Refuse executable directives and references outside the disposable case.
 * Validate every fixture file, including inactive branches, before upstream runs.
 */
function validateIncludeFixture(string $base, array $files, Config $config, ?string $initial): void
{
    $settings = [$initial];
    $references = [];
    foreach ($files as $name => $_source) {
        $source = file_get_contents($base . '/' . $name);
        if (stripos($source, '<!DOCTYPE') !== false) {
            throw new RuntimeException('DTD is outside this oracle probe');
        }
        $xml = simplexml_load_string($source, SimpleXMLElement::class, LIBXML_NONET);
        if ($xml === false || $xml->getName() !== 'ruleset') {
            throw new RuntimeException('Invalid include fixture');
        }
        foreach ($xml->children() as $node) {
            if ($node->getName() === 'description' && count($node->children()) === 0) {
                continue;
            }
            if ($node->getName() === 'config' && count($node->children()) === 0) {
                if ((string) $node['name'] === 'fixture_value') {
                    continue;
                }
                if ((string) $node['name'] === 'installed_paths') {
                    $settings[] = (string) $node['value'];
                    continue;
                }
            }
            if ($node->getName() !== 'rule' || count($node->children()) !== 0) {
                throw new RuntimeException('Unsupported or executable oracle fixture directive');
            }
            $ref = (string) $node['ref'];
            if (str_starts_with($ref, '.') || str_starts_with($ref, '/')) {
                $target = realpath(str_starts_with($ref, '.') ? dirname($base . '/' . $name) . '/' . $ref : $ref);
                if ($target === false || !str_starts_with($target, $base . '/')) {
                    throw new RuntimeException('Reference leaves the disposable fixture');
                }
            } else {
                if (!preg_match('~^[a-zA-Z][a-zA-Z0-9/]*/?[a-zA-Z0-9]*$~D', $ref)) {
                    throw new RuntimeException('Unsafe named reference');
                }
                $references[$ref] = false;
            }
        }
    }
    foreach ($settings as $setting) {
        foreach ($setting === null ? [] : explode(',', $setting) as $entry) {
            if (str_contains($entry, ':') || str_contains($entry, "\0") || str_contains($entry, '\\')) {
                throw new RuntimeException('Unsafe installed path');
            }
            if ($entry === '') {
                continue;
            }
            $target = realpath(str_starts_with($entry, '.') ? '/work/.upstream/PHP_CodeSniffer/' . $entry : $entry);
            if ($target !== false && !str_starts_with($target, $base . '/') && $target !== $base) {
                throw new RuntimeException('Installed path leaves the disposable fixture');
            }
            if (str_starts_with($entry, '/') && !str_starts_with($entry, $base . '/')) {
                throw new RuntimeException('Absolute installed path leaves the fixture');
            }
        }
        $config->setConfigData('installed_paths', $setting, true);
        foreach ($references as $ref => $found) {
            $target = Standards::getInstalledStandardPath($ref);
            if ($target !== null) {
                if (!str_starts_with($target, $base . '/')) {
                    throw new RuntimeException('Named reference leaves the disposable fixture');
                }
                $references[$ref] = true;
            }
        }
    }
    if (in_array(false, $references, true)) {
        throw new RuntimeException('Named reference has no fixture target');
    }
    $config->setConfigData('installed_paths', $initial, true);
}

/**
 * Observe real processRuleset traversal and temporary config precedence only.
 * Fixtures contain config directives and local includes, with no executable PHP.
 * The Ruleset constructor/sniff registration is deliberately bypassed.
 */
function observeIncludes(string $workspace, string $mode): void
{
    define('PHP_CODESNIFFER_CBF', $mode === 'phpcbf');
    define('PHP_CODESNIFFER_VERBOSITY', 0);
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    $cases = json_decode(file_get_contents('/work/fixtures/xml-includes/cases.json'), true, flags: JSON_THROW_ON_ERROR);
    $results = [];
    foreach ($cases['cases'] as $case) {
        $base = $workspace . '/' . $case['id'];
        $config = new Config(['--standard=PSR12']);
        $paths = array_map(static fn($path) => $base . '/' . $path, $case['installed_paths'] ?? []);
        chdir($base);
        $initial = $case['initial_paths'] ?? ($paths === [] ? null : implode(',', $paths));
        if ($initial !== null) {
            $initial = str_replace(['@CASE@', '@REL@'], [$base, '../../' . substr($base, strlen('/work/'))], $initial);
        }
        validateIncludeFixture($base, $case['files'], $config, $initial);
        $config->setConfigData('fixture_value', null, true);
        $class = new ReflectionClass(Ruleset::class);
        $ruleset = $class->newInstanceWithoutConstructor();
        $class->getProperty('config')->setValue($ruleset, $config);
        $messages = new MessageCollector();
        $class->getProperty('msgCache')->setValue($ruleset, $messages);
        $ruleset->processRuleset($base . '/root.xml');
        if ($messages->containsBlockingErrors()) {
            throw new RuntimeException('Unexpected oracle error');
        }
        $paths = array_map(static fn($path) => substr($path, strlen($base) + 1), $ruleset->paths);
        $roots = array_map(static fn($path) => str_replace([$base, '/work/.upstream/PHP_CodeSniffer'], ['@CASE@', '@INSTALL@'], $path), Standards::getInstalledStandardPaths());
        $results[] = ['id' => $case['id'], 'paths' => $paths, 'value' => Config::getConfigData('fixture_value'), 'roots' => $roots];
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}
observeIncludes($argv[1], $argv[2]);
