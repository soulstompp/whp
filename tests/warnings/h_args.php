<?php
// What set_error_handler(), restore_error_handler() and get_error_handler() throw for what they
// are given.
function h($n, $s) { echo "h $n $s\n"; return true; }
try { set_error_handler(5); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { set_error_handler(true); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { set_error_handler([1]); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { set_error_handler(); } catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
try { set_error_handler('h', 1, 2); } catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
try { set_error_handler('h', 'x'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { set_error_handler('missing'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { set_error_handler('\missing'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { get_error_handler(1); } catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
var_dump(get_error_handler());
restore_error_handler(1);
