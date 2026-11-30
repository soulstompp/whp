<?php
try { call_user_func(
  'early'
  ); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
