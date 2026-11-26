<?php
// t() unwrapped: each case catches its own throw
function v(): void { echo "v "; } function nt(): never { throw new Exception("thrown"); } function nr(): never { echo "n "; }
function nx(): never { echo "exit\n"; exit(0); } function ne(): never { while (true) { throw new Exception("loop"); } }
echo "1: "; try { var_dump(v()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; $r = v(); var_dump($r);
echo "3: "; try { var_dump(nt()); } catch (Exception $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(nr()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(ne()); } catch (Exception $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; nx();
echo "7: unreached\n";
