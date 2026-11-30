<?php
// The extensions loaded, as PHP lists them, for the names whp has: the base's twelve, in PHP's
// order. (PHP's server lists its own after them: whp's tests hold that.)
$whp = ['Core', 'date', 'lexbor', 'pcre', 'uri', 'json', 'hash', 'SPL', 'Zend OPcache', 'standard', 'random', 'Reflection'];
echo "loaded:\n";
foreach (get_loaded_extensions() as $i => $n) {
    if (in_array($n, $whp, true)) {
        echo $n, "\n";
    }
}
echo "loaded(false):\n";
foreach (get_loaded_extensions(false) as $n) {
    if (in_array($n, $whp, true)) {
        echo $n, "\n";
    }
}
echo "zend:\n", implode("\n", get_loaded_extensions(true)), "\n";
echo "PHP_VERSION ", PHP_VERSION, "\n";
echo "phpversion() ", phpversion(), "\n";
echo "phpversion(null) ", phpversion(null), "\n";
foreach ($whp as $n) {
    echo str_pad($n, 14), ' ', var_export(extension_loaded($n), true), ' ', var_export(phpversion($n), true), "\n";
}
