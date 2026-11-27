<?php declare(strict_types=1);
// The twin of whp's test plugin for a page under strict types: the calls into the typed twins
// are written here, so they take their arguments in this file's mode.
namespace WhpTest\Twin;

function call(string $f, int $min, int $max, array $a) {
    $a = prepared($f, $min, $max, $a);
    $g = 'WhpTest\\Inner\\' . $f;
    try {
        return $g(...$a);
    } catch (\ArgumentCountError $e) {
        throw $e;
    } catch (\TypeError $e) {
        throw retyped($e, $f);
    }
}

require_once __DIR__ . '/body.php';
