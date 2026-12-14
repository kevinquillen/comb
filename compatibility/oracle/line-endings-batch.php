<?php
use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Ruleset;
use PHP_CodeSniffer\Reporter;
use PHP_CodeSniffer\Files\DummyFile;
use PHP_CodeSniffer\Util\ExitCode;
use PHP_CodeSniffer\Util\Tokens;

/** Observe real multi-file reporting with one trusted rule; source is only tokenized. */
function observeBatches(string $input): void
{
    define('PHP_CODESNIFFER_VERBOSITY', 0);
    define('PHP_CODESNIFFER_CBF', false);
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    new Tokens();
    $path = '/tmp/comb-line-endings-batch.xml';
    file_put_contents($path, '<ruleset><rule ref="Generic.Files.LineEndings"><properties><property name="eolChar" value="\r\n"/></properties></rule></ruleset>');
    $results = [];
    foreach (json_decode(file_get_contents($input), true, flags: JSON_THROW_ON_ERROR) as $batch) {
        $config = new Config(['--standard=' . $path, '--report=json', '--no-cache']);
        $ruleset = new Ruleset($config);
        $reporter = new Reporter($config);
        $metrics = [];
        foreach ($batch['files'] as $entry) {
            $source = hex2bin($entry['source_hex']);
            if ($source === false) { throw new RuntimeException('Invalid source hex'); }
            $config->stdinPath = $entry['name'];
            $file = new DummyFile($source, $ruleset, $config);
            $file->process();
            $reporter->cacheFileReport($file);
            $metrics[] = ['name' => $entry['name'], 'metrics' => $file->getMetrics()];
        }
        ob_start();
        $reporter->printReports();
        $report = ob_get_clean();
        $results[] = ['id' => $batch['id'], 'json_hex' => bin2hex($report),
            'exit_code' => ExitCode::calculate($reporter), 'metrics' => $metrics];
    }
    unlink($path);
    echo json_encode(['short_open_tag' => ini_get('short_open_tag'), 'observations' => $results], JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
}

observeBatches($argv[1]);
