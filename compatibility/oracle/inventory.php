<?php

declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Util\Help;

define('PHP_CODESNIFFER_CBF', false);
define('PHP_CODESNIFFER_VERBOSITY', 0);

$root = '/work/.upstream/PHP_CodeSniffer';
require $root . '/autoload.php';

$config = new Config(['--standard=PSR12']);
$config->restoreDefaults();
if (($argv[1] ?? '') === '--defaults') {
    echo json_encode($config->getSettings(), JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
    exit(0);
}

$paths = ['autoload.php'];
$iterator = new RecursiveIteratorIterator(new RecursiveDirectoryIterator($root . '/src', FilesystemIterator::SKIP_DOTS));
foreach ($iterator as $file) {
    $path = substr($file->getPathname(), strlen($root) + 1);
    if ($file->isFile() && $file->getExtension() === 'php' && !str_contains($path, '/Tests/')) {
        $paths[] = $path;
    }
}
sort($paths, SORT_STRING);

$features = [];
foreach ($paths as $path) {
    $class = $path === 'autoload.php' ? 'PHP_CodeSniffer\\Autoload' : 'PHP_CodeSniffer\\' . str_replace('/', '\\', substr($path, 4, -4));
    $reflection = new ReflectionClass($class);
    $methods = [];
    foreach ($reflection->getMethods() as $method) {
        if ($method->getDeclaringClass()->getName() === $class) {
            $methods[] = [
                'name' => $method->getName(),
                'visibility' => $method->isPublic() ? 'public' : ($method->isProtected() ? 'protected' : 'private'),
                'static' => $method->isStatic(),
                'line' => $method->getStartLine(),
            ];
        }
    }
    usort($methods, static fn(array $a, array $b): int => strcmp($a['name'], $b['name']));
    $kind = match (true) {
        str_starts_with($path, 'src/Standards/') && str_contains($path, '/Sniffs/') && str_ends_with($path, 'Sniff.php') => 'sniff',
        str_starts_with($path, 'src/Tokenizers/') => 'tokenizer',
        str_starts_with($path, 'src/Reports/') => 'report',
        str_starts_with($path, 'src/Generators/') => 'generator',
        str_starts_with($path, 'src/Filters/') => 'filter',
        default => 'source',
    };
    $id = $kind . ':' . $class;
    $fixtures = [];
    if ($kind === 'sniff') {
        if (preg_match('~^src/Standards/([^/]+)/Sniffs/(.+)Sniff\.php$~', $path, $matches) !== 1) {
            throw new RuntimeException('Unrecognized sniff path: ' . $path);
        }
        $id = 'sniff:' . $matches[1] . '.' . str_replace('/', '.', $matches[2]);
        $testPrefix = 'src/Standards/' . $matches[1] . '/Tests/' . $matches[2] . 'UnitTest';
        $fixtures = array_map(static fn(string $file): string => substr($file, strlen($root) + 1), glob($root . '/' . $testPrefix . '*'));
        sort($fixtures, SORT_STRING);
    }
    preg_match_all('/^use ([^;]+);/m', file_get_contents($root . '/' . $path), $imports);
    $features[] = [
        'id' => $id,
        'kind' => $kind,
        'upstream_source' => $path,
        'upstream_fixtures' => $fixtures,
        'class' => $class,
        'declaration' => $reflection->isInterface() ? 'interface' : ($reflection->isTrait() ? 'trait' : 'class'),
        'abstract' => $reflection->isAbstract(),
        'parent' => ($reflection->getParentClass() ?: null)?->getName(),
        'imports' => $imports[1],
        'methods' => $methods,
    ];
}

foreach (glob($root . '/src/Standards/*/ruleset.xml') as $file) {
    $xml = simplexml_load_string(file_get_contents($file), SimpleXMLElement::class, LIBXML_NONET);
    if ($xml === false) {
        throw new RuntimeException('Invalid bundled ruleset: ' . $file);
    }
    $features[] = [
        'id' => 'standard:' . basename(dirname($file)),
        'kind' => 'standard',
        'upstream_source' => substr($file, strlen($root) + 1),
        'upstream_fixtures' => [],
        'rule_references' => array_map(static fn(SimpleXMLElement $rule): string => (string) $rule['ref'], $xml->xpath('//rule[@ref]')),
    ];
}

$help = new Help($config, Help::DEFAULT_LONG_OPTIONS);
$allOptions = (new ReflectionMethod(Help::class, 'getAllOptions'))->invoke($help);
foreach ($allOptions as $category => $options) {
    foreach ($options as $name => $option) {
        if (!is_array($option) || !isset($option['argument'])) {
            continue;
        }
        $features[] = [
            'id' => 'cli:' . $name,
            'kind' => 'cli-option',
            'category' => $category,
            'argument' => $option['argument'],
            'description' => $option['description'],
            'upstream_source' => 'src/Util/Help.php',
            'upstream_fixtures' => ['tests/Core/Util/Help/HelpTest.php'],
        ];
    }
}

usort($features, static fn(array $a, array $b): int => strcmp($a['id'], $b['id']));
$ids = array_column($features, 'id');
if (count($ids) !== count(array_unique($ids))) {
    throw new RuntimeException('Duplicate feature IDs in inventory');
}
$counts = array_count_values(array_column($features, 'kind'));
ksort($counts);
echo json_encode([
    'counts' => $counts,
    'features' => $features,
    'gaps' => [
        'Individual diagnostic suffixes and dynamically composed message codes require per-sniff review.',
        'Imports and rule references are inventoried; the resolved dependency graph is not implemented.',
        'Core fixtures need per-feature mapping before any source API can be claimed passing.',
    ],
], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
