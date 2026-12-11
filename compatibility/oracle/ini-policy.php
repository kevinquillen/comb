<?php
declare(strict_types=1);

define('PHP_CODESNIFFER_CBF', false);
define('PHP_CODESNIFFER_VERBOSITY', 0);
require '/work/.upstream/PHP_CodeSniffer/autoload.php';

$precision = ini_get('precision');
$immutable = ini_get('expose_php');
$cases = [
    'mutable-current' => ['precision', 'precision=' . $precision],
    'mutable-change' => ['precision', 'precision=10'],
    'implicit-one' => ['precision', 'precision'],
    'additional-equals' => ['precision', 'precision=10=20'],
    'unknown-name' => ['some.ini_which_doesnt_exist', 'some.ini_which_doesnt_exist=1234'],
    'immutable-current' => ['expose_php', 'expose_php=' . $immutable],
    'immutable-change' => ['expose_php', 'expose_php=' . ($immutable === '1' ? '0' : '1')],
];
$results = [];
foreach ($cases as $id => [$key, $argument]) {
    ini_set('precision', $precision);
    $before = ini_get($key);
    ob_start();
    try {
        new PHP_CodeSniffer\Config(['-d', $argument, '--version']);
        throw new RuntimeException('Expected a terminal exit');
    } catch (PHP_CodeSniffer\Exceptions\DeepExitException $error) {
        $results[] = ['id' => $id, 'argv' => ['-d', $argument, '--version'],
            'key' => $key, 'before' => $before, 'after' => ini_get($key),
            'code' => $error->getCode(), 'terminal_text' => $error->getMessage(),
            'direct_output' => ob_get_clean()];
    }
}
ini_set('precision', $precision);
echo json_encode(['php_version' => PHP_VERSION, 'scope' => 'Actual pinned Config in a disposable PHP process; only precision/expose_php/unknown-name probes; no analysis or persistent writes', 'results' => $results], JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
