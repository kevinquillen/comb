<?php
declare(strict_types=1);
use PHP_CodeSniffer\Config;
define('PHP_CODESNIFFER_CBF', false);
define('PHP_CODESNIFFER_VERBOSITY', 0);
require '/work/.upstream/PHP_CodeSniffer/autoload.php';

/** Encode the same wrapper as setConfigData without writing the upstream checkout. */
function literalDocument(array $data, bool $short): string
{
    $value = var_export($data, true);
    if ($short) { $value = '[' . substr($value, strlen('array ('), -1) . ']'; }
    return "<?php\n \$phpCodeSnifferConfig = " . $value . ";\n?>";
}

/** Observe actual temporary set/delete operations on trusted byte strings only. */
function observePersistentData(): void
{
    $suite = json_decode(file_get_contents('/work/fixtures/persistent-data/cases.json'), true, flags: JSON_THROW_ON_ERROR);
    $config = new Config(['--standard=PSR12']);
    $results = [];
    foreach ($suite['cases'] as $case) {
        $data = [];
        foreach ($case['initial'] as [$key, $value]) { $data[hex2bin($key)] = hex2bin($value); }
        $input = literalDocument($data, $case['short']);
        (new ReflectionProperty(Config::class, 'configData'))->setValue(null, $data);
        foreach ($case['operations'] as [$key, $value]) {
            $config->setConfigData(hex2bin($key), $value === null ? null : hex2bin($value), true);
        }
        $data = Config::getAllConfigData();
        $entries = [];
        foreach ($data as $key => $value) { $entries[] = [bin2hex((string) $key), bin2hex($value)]; }
        $results[] = ['id' => $case['id'], 'input_hex' => bin2hex($input), 'entries' => $entries,
            'encoded_hex' => bin2hex(literalDocument($data, false))];
    }
    echo json_encode($results, JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
}
observePersistentData();
