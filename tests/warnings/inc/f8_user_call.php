<?php
function inc_own($a = null) { throw new Exception("own"); }
try { call_user_func(
  'inc_own'
  ); } catch (Exception $e) { echo $e->getLine(), " ", $e->getTrace()[0]['line'], "\n"; }
try { call_user_func(
  'inc_later'
  ); } catch (Exception $e) { echo $e->getLine(), " ", $e->getTrace()[0]['line'], "\n"; }
function inc_later() { throw new Exception("later"); }
try { call_user_func(
  'strlen'
  ); } catch (Error $e) { echo $e->getMessage(), " ", $e->getLine(), "\n"; }
