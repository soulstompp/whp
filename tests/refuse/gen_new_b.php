<?php
function gen() { yield 1; yield 2; }
try { var_dump(array_map(fn($x) => $x, gen())); } catch (TypeError $e) { echo $e->getMessage(), "\n"; } // refused here
try { var_dump(array_filter(gen())); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(array_map(fn($x) => $x)); } catch (ArgumentCountError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { var_dump(array_filter(fn($x) => $x)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
