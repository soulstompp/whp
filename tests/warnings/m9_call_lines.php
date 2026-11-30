<?php
class A {
    function b() {
        throw new Exception();
    }
    static function s() {
        throw new Exception();
    }
}
function t($e) {
    echo $e->getLine(), " ", $e->getTrace()[0]['line'] ?? '-', "\n";
}
$o = new A;
$m = 'b';
$sm = 's';
$n = null;
try { $n
  ->
  b
  (); } catch (Error $e) { t($e); }
try { Nope
  ::
  s
  (); } catch (Error $e) { t($e); }
try { $o
  ?->
  b
  (); } catch (Exception $e) { t($e); }
try { A
  ::
  nope
  (); } catch (Error $e) { t($e); }
try { A
  ::
  $sm
  (); } catch (Exception $e) { t($e); }
try { $o->{'b'}
  (); } catch (Exception $e) { t($e); }
try { $o->
  $m(
  ); } catch (Exception $e) { t($e); }
(new A())
    ->
    b
    ();
