<?php

declare(strict_types=1);

use PHP_CodeSniffer\Ruleset;

/**
 * Observe the pinned XML input boundary and private mode predicate only.
 *
 * Constructing Ruleset is deliberately avoided: this probe must not resolve
 * references, run autoloaders, instantiate sniffs, or apply configuration.
 * Libxml errors stay internal; the observed malformed-input contract is rejection,
 * not a claim about matching future native CLI diagnostics.
 */
function observeXmlModel(string $inputPath, string $mode): void
{
    define('PHP_CODESNIFFER_CBF', $mode === 'phpcbf');
    define('PHP_CODESNIFFER_VERBOSITY', 0);
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    $class = new ReflectionClass(Ruleset::class);
    $ruleset = $class->newInstanceWithoutConstructor();
    $predicate = $class->getMethod('shouldProcessElement');
    $project = function (SimpleXMLElement $node) use (&$project, $ruleset, $predicate): array {
        $settings = [];
        foreach ($node->attributes() as $name => $value) {
            $settings[] = [$name, (string) $value];
        }
        $children = [];
        foreach ($node->children() as $child) {
            $children[] = $project($child);
        }
        return [
            'kind' => $node->getName(),
            'settings' => $settings,
            'text' => (string) $node,
            'applies' => $predicate->invoke($ruleset, $node),
            'property_form' => $node->getName() === 'property'
                ? ((string) $node['type'] === 'array' ? 'array' : 'scalar') : null,
            'children' => $children,
        ];
    };
    $results = [];
    libxml_use_internal_errors(true);
    foreach (json_decode(file_get_contents($inputPath), true, flags: JSON_THROW_ON_ERROR) as $case) {
        $node = simplexml_load_string($case['xml'], SimpleXMLElement::class, LIBXML_NONET);
        if ($node === false) {
            $results[] = ['id' => $case['id'], 'status' => 'invalid'];
        } else {
            $results[] = ['id' => $case['id'], 'status' => 'parsed', 'document' => $project($node)];
        }
        libxml_clear_errors();
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}

observeXmlModel($argv[1], $argv[2]);
