<?php
// Whp\Sqlc\prepare() for PHP's own binary: the twin whp ships in its php/ directory, reading the
// statements composed beside this example, in ../composed and in each directory of ../counts.
// Under whp the function is built in, and nothing more is read.
if (!function_exists('Whp\Sqlc\prepare')) {
    require_once __DIR__ . '/../../../php/sqlc.php';
    Whp\Sqlc\Twin\composed_in(__DIR__ . '/../composed', ...(glob(__DIR__ . '/../counts/*', GLOB_ONLYDIR) ?: []));
}
