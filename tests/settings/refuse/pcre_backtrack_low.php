<?php
// pcre.backtrack_limit below PHP's default, from the command line: a match may reach it as PCRE
// counts its steps, which whp's engine does not, so every match is refused.
echo ini_get('pcre.backtrack_limit'), "\n";
var_dump(preg_match_all('/.*\p{N}/', '0123456789', $m)); // refused here
var_dump(preg_last_error() === PREG_BACKTRACK_LIMIT_ERROR);
