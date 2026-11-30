<?php
// ini_parse_quantity over each line of quantities.txt (stripcslashes read): the input, the
// answer, and whether PHP warned.
foreach (file('/w/quantities.txt', FILE_IGNORE_NEW_LINES) as $line) {
    $q = stripcslashes($line);
    $warned = false;
    set_error_handler(function () use (&$warned) { $warned = true; return true; });
    $n = ini_parse_quantity($q);
    restore_error_handler();
    echo "q\t", $line, "\t", $n, "\t", $warned ? 'warns' : 'quiet', "\n";
}
echo "end\n";
