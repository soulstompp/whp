<?php
// The page's path in $_SERVER's four keys and as $argv[0], each as the command line wrote it.
foreach (['PHP_SELF', 'SCRIPT_NAME', 'SCRIPT_FILENAME', 'PATH_TRANSLATED'] as $k) {
    echo $k, ' ', $_SERVER[$k], "\n";
}
echo 'argv ', $argv[0], "\n";
