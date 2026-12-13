<?php
declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Ruleset;
use PHP_CodeSniffer\Util\MessageCollector;
use PHP_CodeSniffer\Util\Standards;
use PHP_CodeSniffer\Util\Writers\StatusWriter;

/** Validate all XML before processing any document, including inactive branches. */
function validatePlanFixture(string $base, array $files, Config $config, ?string $initial, array $runtime): void
{
    $settings = [$initial];
    foreach ($runtime as [$key, $value]) {
        if (!in_array($key, ['fixture_value', 'installed_paths'], true)) { throw new RuntimeException('Unsupported runtime probe key'); }
        if ($key === 'installed_paths') { $settings[] = $value; }
    }
    $standards = [];
    foreach ($files as $name => $_source) {
        $source = file_get_contents($base . '/' . $name);
        if (stripos($source, '<!DOCTYPE') !== false) {
            throw new RuntimeException('DTD is outside this plan probe');
        }
        $xml = simplexml_load_string($source, SimpleXMLElement::class, LIBXML_NONET);
        if ($xml === false || $xml->getName() !== 'ruleset') {
            throw new RuntimeException('Invalid plan fixture XML');
        }
        foreach ($xml->children() as $node) {
            $kind = $node->getName();
            if ($kind === 'description' && count($node->children()) === 0) {
                continue;
            }
            if ($kind === 'exclude-pattern' && count($node->children()) === 0) { continue; }
            if ($kind === 'arg' && count($node->children()) === 0) {
                $long = ['colors', 'no-colors', 'cache', 'no-cache', 'report-width', 'tab-width', 'parallel', 'severity', 'error-severity', 'warning-severity', 'extensions', 'file-list', 'stdin-path', 'report', 'encoding', 'standard', 'sniffs', 'exclude', 'generator', 'bootstrap', 'filter', 'ignore', 'suffix', 'basepath', 'ignore-annotations'];
                if (isset($node['name'])) {
                    if (!in_array((string) $node['name'], $long, true) && !str_starts_with((string) $node['name'], 'report-')) {
                        throw new RuntimeException('Argument is outside deferred plan scope');
                    }
                } elseif (strspn((string) $node['value'], 'psqvnwmlae') !== strlen((string) $node['value'])) {
                    throw new RuntimeException('Short argument is outside deferred plan scope');
                }
                continue;
            }
            if ($kind === 'config' && count($node->children()) === 0) {
                if ((string) $node['name'] === 'fixture_value') {
                    continue;
                }
                if ((string) $node['name'] === 'installed_paths') {
                    $settings[] = (string) $node['value'];
                    continue;
                }
            }
            if ($kind !== 'rule') {
                throw new RuntimeException('Unsupported or executable plan directive');
            }
            if (!isset($node['ref'])) {
                continue;
            }
            $references = [(string) $node['ref']];
            foreach ($node->children() as $group) {
                if ($group->getName() === 'exclude' && count($group->children()) === 0) {
                    if (isset($group['name']) && count(explode('.', (string) $group['name'])) !== 4) {
                        $references[] = (string) $group['name'];
                    }
                    continue;
                }
                if (in_array($group->getName(), ['severity', 'type', 'message', 'exclude-pattern', 'include-pattern'], true) && count($group->children()) === 0) { continue; }
                if ($group->getName() !== 'properties') {
                    throw new RuntimeException('Rule operation is outside property probe');
                }
                foreach ($group->children() as $property) {
                    if ($property->getName() !== 'property' || str_ends_with((string) $property['name'], '[]')) {
                        throw new RuntimeException('Unsupported property operation');
                    }
                    foreach ($property->children() as $element) {
                        if ($element->getName() !== 'element' || count($element->children()) !== 0) {
                            throw new RuntimeException('Unsupported property element');
                        }
                    }
                }
            }
            foreach ($references as $ref) {
                if (str_starts_with($ref, 'Internal.')) { continue; }
                if (str_contains($ref, ':') || str_contains($ref, '\\') || str_contains($ref, "\0") || str_starts_with($ref, '~/')) {
                    throw new RuntimeException('Unsafe plan reference');
                }
                if (str_starts_with($ref, '.') || str_starts_with($ref, '/')) {
                    $target = realpath(str_starts_with($ref, '.') ? dirname($base . '/' . $name) . '/' . $ref : $ref);
                    if ($target === false || !str_starts_with($target, $base . '/')) {
                        throw new RuntimeException('Reference leaves plan fixture');
                    }
                } else {
                    if (in_array('..', explode('/', $ref), true)) {
                        throw new RuntimeException('Named reference leaves plan fixture');
                    }
                    $standard = explode('.', explode('/', $ref)[0])[0];
                    $standards[$standard] = true;
                }
            }
        }
    }
    foreach ($settings as $setting) {
        foreach ($setting === null ? [] : explode(',', $setting) as $entry) {
            if (str_contains($entry, ':') || str_contains($entry, '\\') || str_contains($entry, "\0")) {
                throw new RuntimeException('Unsafe installed path');
            }
            if ($entry === '') {
                continue;
            }
            $target = realpath(str_starts_with($entry, '.') ? '/work/.upstream/PHP_CodeSniffer/' . $entry : $entry);
            if ($target !== false && $target !== $base && !str_starts_with($target, $base . '/')) {
                throw new RuntimeException('Installed path leaves plan fixture');
            }
            if (str_starts_with($entry, '/') && !str_starts_with($entry, $base . '/')) {
                throw new RuntimeException('Absolute installed path leaves plan fixture');
            }
        }
        $config->setConfigData('installed_paths', $setting, true);
        foreach ($standards as $standard => $_) {
            $path = Standards::getInstalledStandardPath($standard);
            if ($path !== null && !str_starts_with($path, $base . '/')) {
                throw new RuntimeException('Named standard resolves outside plan fixture');
            }
        }
    }
    $config->setConfigData('installed_paths', $initial, true);
}

/** Encode typed values from the pinned conversion method without loading a sniff. */
function propertySnapshot(Ruleset $ruleset): array
{
    $key = static fn($k) => is_int($k) ? ['integer' => $k] : ['bytes' => bin2hex($k)];
    $encode = static function ($v) use (&$encode, $key): array {
        if ($v === null) { return ['null' => true]; }
        if (is_bool($v)) { return ['boolean' => $v]; }
        if (is_string($v)) { return ['bytes' => bin2hex($v)]; }
        $items = [];
        foreach ($v as $k => $item) { $items[] = ['key' => $key($k), 'value' => $encode($item)]; }
        return ['array' => $items];
    };
    $convert = new ReflectionMethod(Ruleset::class, 'getRealPropertyValue');
    $result = [];
    foreach ($ruleset->ruleset as $code => $entry) {
        if (!isset($entry['properties'])) { continue; }
        $properties = [];
        foreach ($entry['properties'] as $name => $property) {
            $properties[] = ['name' => $key($name), 'value' => $encode($convert->invoke($ruleset, $property['value'])), 'scope' => $property['scope'], 'extend' => $property['extend'] ?? null];
        }
        $result[] = ['code' => $key($code), 'properties' => $properties];
    }
    return $result;
}

/** Observe actual override metadata, preserving missing values separately from empty text. */
function overrideSnapshot(Ruleset $ruleset): array
{
    $result = [];
    foreach ($ruleset->ruleset as $code => $entry) {
        if (!isset($entry['severity']) && !isset($entry['type']) && !isset($entry['message'])) { continue; }
        $result[] = ['code' => is_int($code) ? ['integer' => $code] : ['bytes' => bin2hex($code)], 'severity' => $entry['severity'] ?? null, 'type' => $entry['type'] ?? null, 'message_hex' => isset($entry['message']) ? bin2hex($entry['message']) : null];
    }
    return $result;
}

/** Observe actual getters without regex compilation or file filtering. */
function patternSnapshot(Ruleset $ruleset): array
{
    $key = static fn($k) => is_int($k) ? ['integer' => $k] : ['bytes' => bin2hex($k)];
    $encode = static function (array $entries) use ($key): array {
        $result = [];
        foreach ($entries as $k => $value) {
            if (is_string($value)) { $value = ['global' => bin2hex($value)]; }
            else {
                $patterns = [];
                foreach ($value as $pattern => $type) { $patterns[] = ['key' => $key($pattern), 'type_hex' => bin2hex($type)]; }
                $value = ['rule' => $patterns];
            }
            $result[] = ['key' => $key($k), 'value' => $value];
        }
        return $result;
    };
    return ['ignore' => $encode($ruleset->getIgnorePatterns()), 'include' => $encode($ruleset->getIncludePatterns())];
}

/** Observe actual processing and debug rule order without sniff registration. */
function observePlan(string $workspace, string $mode): void
{
    define('PHP_CODESNIFFER_CBF', $mode === 'phpcbf');
    define('PHP_CODESNIFFER_VERBOSITY', 2);
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    require_once __DIR__ . '/selected-rulesets.php';
    /** Capture deferred argument calls; initialize only trusted constructor options. */
    class DeferredArgumentConfig extends Config
    {
        public bool $capture = false;
        public array $argumentBatches = [];

        /** Observe raw selection without applying values, paths or process effects. */
        public function setCommandLineValues(array $args)
        {
            if (!$this->capture) {
                parent::setCommandLineValues($args);
                return;
            }
            $caller = debug_backtrace(0, 2)[1];
            $this->argumentBatches[] = ['cwd' => getcwd(), 'depth' => $caller['args'][1] ?? 0, 'argv_hex' => array_map('bin2hex', $args)];
        }
    }
    $stream = fopen('php://memory', 'w+');
    (new ReflectionProperty(StatusWriter::class, 'stream'))->setValue(null, $stream);
    $suite = json_decode(file_get_contents('/work/fixtures/ruleset-plan/cases.json'), true, flags: JSON_THROW_ON_ERROR);
    $results = [];
    foreach ($suite['cases'] as $case) {
        $base = $workspace . '/' . $case['id'];
        chdir($base);
        (new ReflectionProperty(Config::class, 'configData'))->setValue(null, []);
        $config = new DeferredArgumentConfig(['--standard=PSR12']);
        $config->capture = true;
        $roots = array_map(static fn($p) => $base . '/' . $p, $case['installed_paths']);
        $initial = $case['initial_paths'] ?? ($roots === [] ? null : implode(',', $roots));
        $runtime = array_map(static fn($pair) => [$pair[0], str_replace('@CASE@', $base, $pair[1])], $case['runtime_config'] ?? []);
        validatePlanFixture($base, $case['files'], $config, $initial, $runtime);
        $config->setConfigData('fixture_value', $case['initial_value'] ?? null, true);
        $config->capture = false;
        foreach ($runtime as [$key, $value]) { $config->setCommandLineValues(['--runtime-set', $key, $value]); }
        $config->capture = true;
        $class = new ReflectionClass(Ruleset::class);
        $ruleset = $class->newInstanceWithoutConstructor();
        $class->getProperty('config')->setValue($ruleset, $config);
        $messages = new MessageCollector();
        $class->getProperty('msgCache')->setValue($ruleset, $messages);
        ftruncate($stream, 0);
        rewind($stream);
        if (isset($case['selected_standards'])) {
            $config->standards = array_map(static fn($v) => str_replace('@CASE@', $base, $v), $case['selected_standards']);
            try { $capture = captureSelectedRulesets($config, $base); }
            catch (\PHP_CodeSniffer\Exceptions\DeepExitException $error) {
                if (($case['expect_error'] ?? false) !== true) { throw new RuntimeException('Unexpected selected-standard error'); }
                $results[] = ['id' => $case['id'], 'raw_error' => $error->getMessage(), 'error' => substr(explode("\n", $error->getMessage())[0], 7)];
                continue;
            }
            $ruleset = $capture->ruleset; $files = $capture->files;
            $messages = $class->getProperty('msgCache')->getValue($ruleset);
        } else { $files = $ruleset->processRuleset($base . '/root.xml'); }
        if ($messages->containsBlockingErrors()) {
            $errors = (new ReflectionProperty(MessageCollector::class, 'cache'))->getValue($messages);
            if (($case['expect_error'] ?? false) !== true || count($errors) !== ($case['expected_error_count'] ?? 1)
                || count(array_filter($errors, static fn($error) => $error['type'] === MessageCollector::ERROR)) !== count($errors)) {
                throw new RuntimeException('Unexpected plan oracle error: ' . json_encode($errors));
            }
            $results[] = ['id' => $case['id'], 'error' => implode("\n", array_column($errors, 'message'))];
            continue;
        }
        if ($case['expect_error'] ?? false) {
            throw new RuntimeException('Expected property error was not observed');
        }
        rewind($stream);
        $trace = stream_get_contents($stream);
        preg_match_all('/^(\t*)Processing rule "(.*)"\r?$/m', $trace, $matches, PREG_SET_ORDER);
        $rules = array_map(static fn($match) => ['reference' => $match[2], 'depth' => strlen($match[1]) - 1], $matches);
        if ($case['id'] === 'category-and-repeat' && count($rules) !== 2) {
            throw new RuntimeException('Plan trace adapter did not observe both known rules');
        }
        $normalize = static fn($p) => str_replace([$base, $workspace], ['@CASE@', '@WORKSPACE@'], $p);
        $paths = array_map(static fn($p) => substr($p, strlen($base) + 1), $ruleset->paths);
        $roots = array_map(static fn($p) => str_replace([$base, '/work/.upstream/PHP_CodeSniffer'], ['@CASE@', '@INSTALL@'], $p), Standards::getInstalledStandardPaths());
        $history = $class->getProperty('rulesetDirs')->getValue($ruleset);
        $arguments = array_map(static fn($batch) => ['cwd' => $normalize($batch['cwd']), 'depth' => $batch['depth'], 'argv_hex' => $batch['argv_hex']], $config->argumentBatches);
        $result = ['id' => $case['id'], 'paths' => $paths, 'value' => Config::getConfigData('fixture_value'), 'roots' => $roots, 'files' => array_map($normalize, $files), 'history' => array_map($normalize, $history), 'rules' => $rules, 'arguments' => $arguments, 'properties' => propertySnapshot($ruleset), 'overrides' => overrideSnapshot($ruleset), 'patterns' => patternSnapshot($ruleset)];
        if (isset($case['selected_standards'])) { $result['name_hex'] = bin2hex($ruleset->name); }
        $results[] = $result;
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}
observePlan($argv[1], $argv[2]);
