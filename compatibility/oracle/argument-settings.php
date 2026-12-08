<?php
declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Ruleset;
use PHP_CodeSniffer\Exceptions\DeepExitException;
use PHP_CodeSniffer\Util\MessageCollector;

/** Refuse executable, early-exit and traversal-changing options before Config runs. */
function validateSettingsArg(string $arg, string $base): void
{
    if ($arg === '' || $arg === '--') {
        return;
    }
    if (str_starts_with($arg, '--')) {
        $name = explode('=', substr($arg, 2), 2)[0];
        if (!in_array($name, ['colors', 'no-colors', 'cache', 'no-cache', 'report-width', 'tab-width', 'parallel', 'severity', 'error-severity', 'warning-severity', 'extensions', 'bogus'], true)) {
            throw new RuntimeException('Unsafe settings option');
        }
        if (str_starts_with($arg, '--cache=')) {
            $value = substr($arg, 8);
            if (str_contains($value, ':') || str_contains($value, '\\') || str_starts_with($value, '~/') || in_array('..', explode('/', $value), true) || (str_starts_with($value, '/') && !str_starts_with($value, $base . '/'))) {
                throw new RuntimeException('Unsafe cache path');
            }
        }
        return;
    }
    if (!str_starts_with($arg, '-') || $arg === '-' || strspn(substr($arg, 1), 'psqvnwmlz-') !== strlen($arg) - 1) {
        throw new RuntimeException('Unsafe settings short argument');
    }
}

/** Validate every XML document before invoking actual ruleset processing. */
function validateSettingsXml(string $base, array $files): void
{
    foreach ($files as $name => $_source) {
        $source = file_get_contents($base . '/' . $name);
        if (stripos($source, '<!DOCTYPE') !== false) {
            throw new RuntimeException('DTD is outside settings probe');
        }
        $xml = simplexml_load_string($source, SimpleXMLElement::class, LIBXML_NONET);
        if ($xml === false || $xml->getName() !== 'ruleset') {
            throw new RuntimeException('Invalid settings XML');
        }
        foreach ($xml->children() as $node) {
            if (count($node->children()) !== 0) {
                throw new RuntimeException('Nested settings XML operation');
            }
            if ($node->getName() === 'arg') {
                $arg = isset($node['name']) ? '--' . (string) $node['name'] . (isset($node['value']) ? '=' . (string) $node['value'] : '') : '-' . (string) $node['value'];
                validateSettingsArg($arg, $base);
            } elseif ($node->getName() === 'rule') {
                $ref = (string) $node['ref'];
                $target = realpath(dirname($base . '/' . $name) . '/' . $ref);
                if (!str_starts_with($ref, '.') || $target === false || !str_starts_with($target, $base . '/') || !str_ends_with($target, '.xml')) {
                    throw new RuntimeException('Settings include leaves fixture');
                }
            } else {
                throw new RuntimeException('Unsupported settings XML directive');
            }
        }
    }
}

/** Apply the real Config parser to safe argv batches and optional plain XML. */
function observeSettings(string $workspace, string $mode): void
{
    define('PHP_CODESNIFFER_CBF', $mode === 'phpcbf');
    define('PHP_CODESNIFFER_VERBOSITY', 0);
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    $suite = json_decode(file_get_contents('/work/fixtures/argument-settings/cases.json'), true, flags: JSON_THROW_ON_ERROR);
    $results = [];
    foreach ($suite['cases'] as $case) {
        $base = $workspace . '/' . $case['id'];
        chdir($base);
        $cli = array_map(static fn($arg) => str_replace('@CASE@', $base, $arg), $case['cli']);
        foreach ($cli as $arg) {
            validateSettingsArg($arg, $base);
        }
        foreach ($case['batches'] as $batch) {
            foreach ($batch['args'] as $arg) {
                validateSettingsArg(str_replace('@CASE@', $base, $arg), $base);
            }
        }
        validateSettingsXml($base, $case['xml']);
        (new ReflectionProperty(Config::class, 'configData'))->setValue(null, []);
        try {
            $config = new Config(array_merge(['--standard=PSR12'], $cli));
            foreach ($case['batches'] as $batch) {
                chdir($base . ($batch['cwd'] === '' ? '' : '/' . $batch['cwd']));
                $config->setCommandLineValues(array_map(static fn($arg) => str_replace('@CASE@', $base, $arg), $batch['args']));
            }
            if ($case['xml'] !== []) {
                chdir($base);
                $class = new ReflectionClass(Ruleset::class);
                $ruleset = $class->newInstanceWithoutConstructor();
                $class->getProperty('config')->setValue($ruleset, $config);
                $messages = new MessageCollector();
                $class->getProperty('msgCache')->setValue($ruleset, $messages);
                $ruleset->processRuleset($base . '/root.xml');
                if ($messages->containsBlockingErrors()) {
                    throw new RuntimeException('Unexpected settings ruleset error');
                }
            }
            $all = $config->getSettings();
            $state = array_intersect_key($all, array_flip(['colors','cache','cacheFile','reportWidth','tabWidth','parallel','errorSeverity','warningSeverity','verbosity','showSources','showProgress','quiet','recordErrors','local','trackTime']));
            $state['cacheFile'] = $state['cacheFile'] === null ? null : str_replace($base, '@CASE@', $state['cacheFile']);
            $state['extensions'] = array_map(static fn($key) => is_int($key) ? ['integer' => $key] : ['bytes' => bin2hex($key)], array_keys($all['extensions']));
            $results[] = ['id' => $case['id'], 'state' => $state];
        } catch (DeepExitException $error) {
            $raw = str_replace($base, '@CASE@', $error->getMessage());
            $first = explode("\n", $raw)[0];
            if (!str_starts_with($first, 'ERROR: ')) {
                throw new RuntimeException('Unrecognized settings exception');
            }
            $results[] = ['id' => $case['id'], 'error' => ['code' => $error->getCode(), 'first_line' => substr($first, 7)], 'raw_error' => $raw];
        }
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}
observeSettings($argv[1], $argv[2]);
