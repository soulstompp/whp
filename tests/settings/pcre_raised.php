<?php
// The PCRE limits at or above PHP's defaults: a match runs as under the defaults.
echo ini_get('pcre.backtrack_limit'), " ", ini_get('pcre.recursion_limit'), "\n";
var_dump(preg_match_all('/.*\p{N}/', '0123456789', $m), preg_last_error_msg());
var_dump(preg_split('/(\d*)/', 'ab2c3u'), preg_last_error_msg());
ini_set('pcre.recursion_limit', '100000');
var_dump(preg_match('/\p{Ll}(\p{L}((\p{Ll}\p{Ll})))/', 'aeiou', $m), $m);
ini_set('pcre.backtrack_limit', '1M');
var_dump(preg_replace('/a+/', 'b', 'caaat'), preg_last_error());
