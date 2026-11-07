<?php
// max and min over NAN: PHP 8.5.11 answers max(NAN, 1) with 1 on its command line and NAN under
// php -S, and max(1, NAN) the other way round, so whp refuses both.
var_dump(max(NAN, 1)); // refused here
