<?php
/** Observe the pinned File, real rule, Reporter and exit calculator on trusted inputs. */
define('PHP_CODESNIFFER_VERBOSITY', 0);
define('PHP_CODESNIFFER_CBF', false);
require '/work/.upstream/PHP_CodeSniffer/autoload.php';

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Ruleset;
use PHP_CodeSniffer\Reporter;
use PHP_CodeSniffer\Files\DummyFile;
use PHP_CodeSniffer\Util\ExitCode;
use PHP_CodeSniffer\Util\Tokens;

new Tokens();
$results = [];
foreach (json_decode(file_get_contents($argv[1]), true, flags: JSON_THROW_ON_ERROR) as $index => $case) {
    $source = hex2bin($case['source_hex']);
    if ($source === false) { throw new RuntimeException('Invalid source bytes'); }
    $property = '';
    if ($case['eol_property'] !== null) {
        $value = htmlspecialchars($case['eol_property'], ENT_QUOTES | ENT_XML1, 'UTF-8');
        $property = '<properties><property name="eolChar" value="' . $value . '"/></properties>';
    }
    $xml = '<ruleset name="Pilot"><rule ref="Generic.Files.LineEndings">' . $property . '</rule></ruleset>';
    $path = '/tmp/comb-line-endings-' . $index . '.xml';
    file_put_contents($path, $xml);
    $config = new Config(['--standard=' . $path, '--report=json', '--no-cache']);
    $config->stdinPath = $case['stdin'] ? null : 'input.php';
    $ruleset = new Ruleset($config);
    $file = new DummyFile($source, $ruleset, $config);
    $file->process();
    $reporter = new Reporter($config);
    $reporter->cacheFileReport($file);
    ob_start();
    $reporter->printReports();
    $report = ob_get_clean();
    $results[] = ['id' => $case['id'], 'source_hex' => bin2hex($source),
        'ruleset_xml_hex' => bin2hex($xml), 'json_hex' => bin2hex($report),
        'exit_code' => ExitCode::calculate($reporter), 'metrics' => $file->getMetrics(),
        'errors' => $file->getErrors(), 'warnings' => $file->getWarnings()];
    unlink($path);
}
echo json_encode(['short_open_tag' => ini_get('short_open_tag'), 'observations' => $results], JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
