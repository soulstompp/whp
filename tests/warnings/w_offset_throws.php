<?php
$s = 'abc';
try { $s['1x'][0] = 'y'; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { $s[1.5][0] = 'y'; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { $s['1x'] .= 'y'; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { $r = &$s['1x']; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { $s[true]++; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { $s[1.5] = ''; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { var_dump($s["1.5x"]); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
var_dump($s);
