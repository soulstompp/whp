<?php
// trigger_error() and user_error() raise the user levels, the text as given; any other level is
// a ValueError.
var_dump(trigger_error("n1"));
var_dump(trigger_error("w1", E_USER_WARNING));
var_dump(trigger_error("d1", E_USER_DEPRECATED));
var_dump(user_error("n2", E_USER_NOTICE));
trigger_error("with <html> & \"quotes\"\nand a newline", E_USER_WARNING);
trigger_error("", E_USER_NOTICE);
try { trigger_error("w", E_WARNING); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { trigger_error("w", 0); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
function inside() { trigger_error("from fn", E_USER_WARNING); }
inside();
var_dump(trigger_error(5));
var_dump(trigger_error(1.5, E_USER_DEPRECATED));
var_dump(trigger_error(true));
var_dump(trigger_error("s", "512"));
try { trigger_error(); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { trigger_error("a", 1024, 3); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { trigger_error([], 1024); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { trigger_error("w", 2); } catch (ValueError $e) { echo $e, "\n"; }
$l = error_get_last();
echo $l['file'], "\n"; unset($l['file']); var_dump($l);
echo "end\n";
