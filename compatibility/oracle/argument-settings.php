<?php
declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Ruleset;
use PHP_CodeSniffer\Exceptions\DeepExitException;
use PHP_CodeSniffer\Util\MessageCollector;

/** Restrict all path probes and list reads to the generated case. */
function validateSettingsPath(string $path, string $base, string $cwd): void
{
    if (str_contains($path, ':') || str_contains($path, '\\') || str_contains($path, "\0") || str_starts_with($path, '~/') || in_array('..', explode('/', $path), true)) {
        throw new RuntimeException('Unsafe input/settings path');
    }
    $absolute = str_starts_with($path, '/') ? $path : $cwd . '/' . $path;
    $resolved = realpath($absolute);
    if (($absolute !== $base && !str_starts_with($absolute, $base . '/')) || ($resolved !== false && $resolved !== $base && !str_starts_with($resolved, $base . '/'))) {
        throw new RuntimeException('Settings path leaves fixture');
    }
}

/** Refuse executable/early-exit options and preflight every admitted list entry. */
function validateSettingsArg(string $arg, string $base, ?string $cwd = null): void
{
    $cwd ??= $base;
    if ($arg === '' || $arg === '--' || $arg === '-') { return; }
    if (!str_starts_with($arg, '-')) {
        validateSettingsPath($arg, $base, $cwd);
        return;
    }
    if (str_starts_with($arg, '--')) {
        $name = explode('=', substr($arg, 2), 2)[0];
        if (!(str_starts_with($name, 'report-') || in_array($name, ['colors', 'no-colors', 'cache', 'no-cache', 'report-width', 'tab-width', 'parallel', 'severity', 'error-severity', 'warning-severity', 'extensions', 'file-list', 'stdin-path', 'standard', 'report', 'encoding', 'sniffs', 'exclude', 'generator', 'bootstrap', 'filter', 'interactive', 'explain', 'ignore', 'suffix', 'basepath', 'ignore-annotations', 'bogus'], true))) {
            throw new RuntimeException('Unsafe settings option');
        }
        if ($name === 'bootstrap' && str_contains($arg, '=')) { foreach (explode(',', explode('=', $arg, 2)[1]) as $entry) { validateSettingsPath($entry, $base, $cwd); } }
        if ((in_array($name, ['cache', 'file-list', 'stdin-path', 'basepath'], true) || (str_starts_with($name, 'report-') && $name !== 'report-width')) && str_contains($arg, '=')) {
            $value = explode('=', $arg, 2)[1];
            validateSettingsPath($value, $base, $cwd);
            if ($name === 'file-list') {
                $path = str_starts_with($value, '/') ? $value : $cwd . '/' . $value;
                if (file_exists($path)) {
                    if (!is_file($path)) { throw new RuntimeException('Only regular fixture lists are admitted'); }
                    foreach (file($path) as $line) {
                        $line = trim($line);
                        if ($line !== '') { validateSettingsPath($line, $base, $cwd); }
                    }
                }
            }
        }
        return;
    }
    if (strspn(substr($arg, 1), 'psqvnwmlzae-') !== strlen($arg) - 1) {
        throw new RuntimeException('Unsafe settings short argument');
    }
}

/** Preflight only reviewed constructor runtime data; no terminal or executable options. */
function validateConstructorArgs(array $args, string $base, string $cwd, bool $constructor): void
{
    for ($i = 0; $i < count($args); $i++) {
        if ($constructor && $args[$i] === '--runtime-set') {
            if (!isset($args[$i + 2])) { return; }
            $key = $args[$i + 1]; $value = $args[$i + 2];
            if (!in_array($key, ['installed_paths', 'default_standard', 'severity', 'encoding'], true)) { throw new RuntimeException('Unsupported constructor runtime key'); }
            if ($key === 'installed_paths') { validateSettingsInstalledPaths($value, $base); }
            $i += 2;
        } else { validateSettingsArg($args[$i], $base, $cwd); }
    }
}

/** Keep every XML include/exclusion inside the reviewed disposable document tree. */
function validateSettingsReference(string $ref, string $base, string $directory): void
{
    $target = realpath($directory . '/' . $ref);
    if (!str_starts_with($ref, '.') || $target === false || !str_starts_with($target, $base . '/') || !str_ends_with($target, '.xml')) {
        throw new RuntimeException('Settings include leaves fixture');
    }
}

/** Confine catalog probes to inert fixture paths; installation-relative paths are separate. */
function validateSettingsInstalledPaths(string $value, string $base): void
{
    foreach (explode(',', $value) as $entry) {
        if ($entry === '') { continue; }
        if (str_starts_with($entry, '.')) { throw new RuntimeException('Installation-relative settings paths are outside this probe'); }
        validateSettingsPath($entry, $base, $base);
    }
}

/** Validate every XML document before invoking actual ruleset processing. */
function validateSettingsXml(string $base, array $files): void
{
    foreach ($files as $name => $_source) {
        $source = file_get_contents($base . '/' . $name);
        if (stripos($source, '<!DOCTYPE') !== false) { throw new RuntimeException('DTD is outside settings probe'); }
        $xml = simplexml_load_string($source, SimpleXMLElement::class, LIBXML_NONET);
        if ($xml === false || $xml->getName() !== 'ruleset') { throw new RuntimeException('Invalid settings XML'); }
        $directory = dirname($base . '/' . $name);
        foreach ($xml->children() as $node) {
            if ($node->getName() === 'rule') {
                validateSettingsReference((string) $node['ref'], $base, $directory);
                foreach ($node->children() as $exclude) {
                    if ($exclude->getName() !== 'exclude' || count($exclude->children()) !== 0 || !isset($exclude['name'])) {
                        throw new RuntimeException('Unsupported settings rule operation');
                    }
                    validateSettingsReference((string) $exclude['name'], $base, $directory);
                }
                continue;
            }
            if (count($node->children()) !== 0) { throw new RuntimeException('Nested settings XML operation'); }
            if ($node->getName() === 'arg') {
                $arg = isset($node['name']) ? '--' . (string) $node['name'] . (isset($node['value']) ? '=' . (string) $node['value'] : '') : '-' . (string) $node['value'];
                validateSettingsArg($arg, $base, $directory);
            } elseif ($node->getName() === 'file') {
                validateSettingsArg((string) $node, $base, $directory);
            } elseif ($node->getName() === 'config' && (string) $node['name'] === 'installed_paths') {
                validateSettingsInstalledPaths((string) $node['value'], $base);
            } else { throw new RuntimeException('Unsupported settings XML directive'); }
        }
    }
}

/** Apply the real Config parser to safe argv batches and optional plain XML. */
function observeSettings(string $workspace, string $mode, ?string $onlyCase = null): void
{
    define('PHP_CODESNIFFER_CBF', $mode === 'phpcbf');
    define('PHP_CODESNIFFER_VERBOSITY', 0);
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    require_once __DIR__ . '/selected-rulesets.php';
    $suite = json_decode(file_get_contents('/work/fixtures/argument-settings/cases.json'), true, flags: JSON_THROW_ON_ERROR);
    $results = [];
    foreach ($suite['cases'] as $case) {
        $base = $workspace . '/' . $case['id'];
        if ($onlyCase !== null && $case['id'] !== $onlyCase) { continue; }
        if ($onlyCase === null && array_key_exists('stdin_hex', $case)) {
            $pipes = [];
            $child = proc_open([PHP_BINARY, __FILE__, $workspace, $mode, $case['id']],
                [0 => ['file', $base . '/stdin.bin', 'r'], 1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
            if (!is_resource($child)) { throw new RuntimeException('Cannot start stdin probe'); }
            $stdout = stream_get_contents($pipes[1]);
            $stderr = stream_get_contents($pipes[2]);
            fclose($pipes[1]); fclose($pipes[2]);
            $status = proc_close($child);
            if ($status !== 0 || $stderr !== '') { throw new RuntimeException('Stdin probe failed: ' . $stderr); }
            $observation = json_decode($stdout, true, flags: JSON_THROW_ON_ERROR);
            if (count($observation) !== 1 || $observation[0]['id'] !== $case['id']) { throw new RuntimeException('Unexpected stdin probe result'); }
            $results[] = $observation[0];
            continue;
        }
        $cwd = $base . (($case['cwd'] ?? '') === '' ? '' : '/' . $case['cwd']);
        validateSettingsPath($cwd, $base, $base);
        chdir($cwd);
        $cli = array_map(static fn($arg) => str_replace('@CASE@', $base, $arg), $case['cli']);
        validateConstructorArgs($cli, $base, $cwd, $case['constructor'] ?? false);
        foreach ($case['batches'] as $batch) {
            foreach ($batch['args'] as $arg) {
                validateSettingsArg(str_replace('@CASE@', $base, $arg), $base, $base . ($batch['cwd'] === '' ? '' : '/' . $batch['cwd']));
            }
        }
        validateSettingsXml($base, $case['xml']);
        $initial = [];
        foreach ($case['initial_config'] ?? [] as [$key, $value]) {
            $initial[$key] = str_replace('@CASE@', $base, $value);
            if ($key === 'installed_paths') { validateSettingsInstalledPaths($initial[$key], $base); }
        }
        $runtime = array_map(static fn($pair) => [$pair[0], str_replace('@CASE@', $base, $pair[1])], $case['runtime_config'] ?? []);
        foreach ($runtime as [$key, $value]) {
            if ($key !== 'installed_paths') { throw new RuntimeException('Unsupported settings runtime key'); }
            validateSettingsInstalledPaths($value, $base);
        }
        (new ReflectionProperty(Config::class, 'configData'))->setValue(null, $initial);
        try {
            $constructorArgs = ($case['constructor'] ?? false) ? ($cli === [] ? [''] : $cli) : array_merge([($case['selection_state'] ?? false) ? '--standard=' : '--standard=PSR12'], $cli);
            $config = new Config($constructorArgs);
            foreach ($runtime as [$key, $value]) { $config->setCommandLineValues(['--runtime-set', $key, $value]); }
            foreach ($case['batches'] as $batch) {
                chdir($base . ($batch['cwd'] === '' ? '' : '/' . $batch['cwd']));
                $config->setCommandLineValues(array_map(static fn($arg) => str_replace('@CASE@', $base, $arg), $batch['args']));
            }
            if ($case['load_selected'] ?? false) {
                $registration = captureSelectedRulesets($config, $base);
            } elseif ($case['xml'] !== []) {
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
            $state = array_intersect_key($all, array_flip(['colors','cache','cacheFile','reportWidth','tabWidth','parallel','errorSeverity','warningSeverity','verbosity','showSources','showProgress','quiet','recordErrors','local','trackTime','files','stdin','stdinPath']));
            $state['cacheFile'] = $state['cacheFile'] === null ? null : str_replace($base, '@CASE@', $state['cacheFile']);
            $state['files'] = array_map(static fn($path) => str_replace($base, '@CASE@', $path), $all['files']);
            $state['stdinPath'] = $all['stdinPath'] === null ? null : str_replace($base, '@CASE@', $all['stdinPath']);
            if (array_key_exists('stdin_hex', $case)) { $state['stdinContentHex'] = $all['stdinContent'] === null ? null : bin2hex($all['stdinContent']); }
            if ($case['selection_state'] ?? false) {
                $state['standardsHex'] = array_map(static fn($v) => bin2hex(($v === $base || str_starts_with($v, $base . '/')) ? '@CASE@' . substr($v, strlen($base)) : $v), $all['standards']);
                $state['encodingHex'] = bin2hex($all['encoding']);
                $state['reports'] = array_map(static fn($key) => is_int($key) ? ['integer'=>$key] : ['bytes'=>bin2hex($key)], array_keys($all['reports']));
            }
            if ($case['bootstrap_state'] ?? false) { $state['bootstrapPaths']=array_map(static fn($p)=>str_replace($base,'@CASE@',$p),$all['bootstrap']); }
            if ($case['filter_state'] ?? false) { $state['filterHex']=$all['filter'] === null ? null : bin2hex($all['filter']); }
            if ($case['action_state'] ?? false) { $state['interactive']=$all['interactive']; $state['explain']=$all['explain']; }
            if ($case['generator_state'] ?? false) { $state['generator'] = $all['generator']; }
            if ($case['report_state'] ?? false) {
                $state['reportFile'] = $all['reportFile'] === null ? null : str_replace($base, '@CASE@', $all['reportFile']);
                $state['reportOutputs'] = array_map(static fn($key,$path) => ['key'=> is_int($key) ? ['integer'=>$key] : ['bytes'=>bin2hex($key)], 'path'=>$path === null ? null : str_replace($base, '@CASE@', $path)], array_keys($all['reports']), array_values($all['reports']));
            }
            if ($case['passive_state'] ?? false) {
                $state['annotations'] = $all['annotations'];
                $state['suffixHex'] = bin2hex($all['suffix']);
                $state['basepath'] = $all['basepath'] === null ? null : str_replace($base, '@CASE@', $all['basepath']);
                $state['ignored'] = array_map(static fn($key) => is_int($key) ? ['integer'=>$key] : ['bytes'=>bin2hex($key)], array_keys($all['ignored']));
            }
            if ($case['sniff_state'] ?? false) {
                $state['sniffsHex'] = array_map('bin2hex', $all['sniffs']);
                $state['excludeHex'] = array_map('bin2hex', $all['exclude']);
                if ($case['load_selected'] ?? false) {
                    $state['registration'] = ['restrictionsHex' => array_map('bin2hex', array_keys($registration->restrictions)), 'exclusionsHex' => array_map('bin2hex', array_keys($registration->exclusions))];
                }
            }
            $state['extensions'] = array_map(static fn($key) => is_int($key) ? ['integer' => $key] : ['bytes' => bin2hex($key)], array_keys($all['extensions']));
            $results[] = ['id' => $case['id'], 'state' => $state];
        } catch (DeepExitException $error) {
            $raw = str_replace($base, '@CASE@', $error->getMessage());
            $first = explode("\n", $raw)[0];
            if (!str_starts_with($first, 'ERROR: ')) {
                throw new RuntimeException('Unrecognized settings exception');
            }
            $observation = ['id' => $case['id'], 'error' => ['code' => $error->getCode(), 'first_line' => substr($first, 7)], 'raw_error' => $raw];
            if (($case['generator_state'] ?? false) || (($case['sniff_state'] ?? false) && (str_starts_with($first, 'ERROR: The --sniffs option') || str_starts_with($first, 'ERROR: The --exclude option')))) { $observation['error']['diagnostic_hex'] = bin2hex(substr($raw, 7)); }
            $results[] = $observation;
        }
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}
observeSettings($argv[1], $argv[2], $argv[3] ?? null);
