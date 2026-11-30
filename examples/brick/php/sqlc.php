<?php
// Whp\Sqlc\prepare() for PHP's own binary. Under whp the function is built in, and nothing more
// is read.
if (!function_exists('Whp\Sqlc\prepare')) {
    require_once __DIR__ . '/sqlc_twin.php';
}
