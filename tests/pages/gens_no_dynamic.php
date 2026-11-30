<?php
// A generator takes no property of its own making.
function gen() { yield; }
$gen = gen();
try { $gen->prop = new stdClass; } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { $gen->{'two words'} = 1; } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump(isset($gen->prop));
