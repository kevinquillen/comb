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
function validateIncludeFixture(string $base, array $files): void
{
    foreach ($files as $name => $source) {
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
            if ($node->getName() === 'config' && (string) $node['name'] === 'fixture_value' && count($node->children()) === 0) {
                continue;
            }
            if ($node->getName() !== 'rule' || count($node->children()) !== 0) {
                throw new RuntimeException('Unsupported or executable oracle fixture directive');
            }
            $ref = (string) $node['ref'];
            $target = str_starts_with($ref, '.')
                ? realpath(dirname($base . '/' . $name) . '/' . $ref)
                : Standards::getInstalledStandardPath($ref);
            if ($target === false || $target === null || !str_starts_with($target, $base . '/')) {
                throw new RuntimeException('Reference leaves the disposable fixture');
            }
        }
    }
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
        $config->setConfigData('installed_paths', $paths === [] ? null : implode(',', $paths), true);
        validateIncludeFixture($base, $case['files']);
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
        $results[] = ['id' => $case['id'], 'paths' => $paths, 'value' => Config::getConfigData('fixture_value')];
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}
observeIncludes($argv[1], $argv[2]);
