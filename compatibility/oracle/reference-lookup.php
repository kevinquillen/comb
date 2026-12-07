<?php
declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Ruleset;
use PHP_CodeSniffer\Util\MessageCollector;

define('PHP_CODESNIFFER_CBF', $argv[2] === 'phpcbf');
define('PHP_CODESNIFFER_VERBOSITY', 0);
require '/work/.upstream/PHP_CodeSniffer/autoload.php';

/** Record the path handed to XML processing without reading it or loading PHP. */
final class ReferenceProbe extends Ruleset
{
    public array $selectedRulesets = [];

    /** Intercept recursive processing; this probe only tests target selection. */
    public function processRuleset(string $rulesetPath, int $depth = 0)
    {
        $this->selectedRulesets[] = $rulesetPath;
        return [];
    }
}

/** Refuse path traversal before the actual filesystem-only lookup methods run. */
function validateReference(string $reference, string $base, string $rulesetDir): void
{
    if (str_contains($reference, ':') || str_contains($reference, "\0") || str_contains($reference, '\\') || str_starts_with($reference, '~/')) {
        throw new RuntimeException('Unsafe reference probe');
    }
    if (str_starts_with($reference, '/')) {
        if (!str_starts_with($reference, $base . '/') || in_array('..', explode('/', $reference), true)) {
            throw new RuntimeException('Absolute probe leaves fixture');
        }
    } elseif (str_starts_with($reference, '.')) {
        $parts = explode('/', substr($rulesetDir, strlen($base) + 1));
        foreach (explode('/', $reference) as $part) {
            if ($part === '..') {
                if (array_pop($parts) === null) {
                    throw new RuntimeException('Relative probe leaves fixture');
                }
            } elseif ($part !== '.' && $part !== '') {
                $parts[] = $part;
            }
        }
    } elseif (in_array('..', explode('/', $reference), true)) {
        throw new RuntimeException('Unsafe named path traversal');
    }
}

/** Observe actual private expansion with inert files and an intercepted XML call. */
function observeReferences(string $workspace): void
{
    $suite = json_decode(file_get_contents('/work/fixtures/reference-lookup/cases.json'), true, flags: JSON_THROW_ON_ERROR);
    $class = new ReflectionClass(Ruleset::class);
    $method = $class->getMethod('expandRulesetReference');
    $cache = new ReflectionProperty(MessageCollector::class, 'cache');
    $results = [];
    foreach ($suite['cases'] as $case) {
        $base = $workspace . '/' . $case['id'];
        $cwd = $base . ($case['cwd'] === '' ? '' : '/' . $case['cwd']);
        $rulesetDir = $base . '/' . $case['ruleset_dir'];
        chdir($cwd);
        $config = new Config(['--standard=PSR12']);
        $roots = array_map(static fn($p) => $base . '/' . $p, $case['roots']);
        $config->setConfigData('installed_paths', $roots === [] ? null : implode(',', $roots), true);
        $probe = (new ReflectionClass(ReferenceProbe::class))->newInstanceWithoutConstructor();
        $class->getProperty('config')->setValue($probe, $config);
        $class->getProperty('rulesetDirs')->setValue($probe, array_map(static fn($p) => $base . '/' . $p, $case['history']));
        foreach ($case['references'] as $index => $reference) {
            $reference = str_replace('@CASE@', $base, $reference);
            validateReference($reference, $base, $rulesetDir);
            $messages = new MessageCollector();
            $class->getProperty('msgCache')->setValue($probe, $messages);
            $probe->selectedRulesets = [];
            $files = $method->invoke($probe, $reference, $rulesetDir);
            $errors = array_column($cache->getValue($messages), 'message');
            $history = $class->getProperty('rulesetDirs')->getValue($probe);
            $normalize = static fn($p) => str_replace([$base, $workspace], ['@CASE@', '@WORKSPACE@'], $p);
            $kind = $errors !== [] ? 'error' : ($probe->selectedRulesets !== [] ? 'ruleset' : (str_starts_with($reference, 'Internal.') ? 'internal' : 'sniffs'));
            $results[] = [
                'id' => $case['id'] . '/' . $index,
                'kind' => $kind,
                'files' => array_map($normalize, $files),
                'rulesets' => array_map($normalize, $probe->selectedRulesets),
                'history' => array_map($normalize, $history),
                'errors' => array_map($normalize, $errors),
            ];
        }
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}
observeReferences($argv[1]);
