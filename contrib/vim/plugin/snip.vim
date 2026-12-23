if exists('g:loaded_snip_vim')
  finish
endif
let g:loaded_snip_vim = 1

function! s:bin() abort
  return get(g:, 'snip_command', 'snip')
endfunction

function! s:run(args) abort
  let output = systemlist(shellescape(s:bin()) . ' ' . a:args . ' 2>&1')
  if v:shell_error
    echohl ErrorMsg
    echomsg empty(output) ? 'snip: command failed' : join(output, "\n")
    echohl None
    return []
  endif
  return output
endfunction

function! s:find_hint(first, last, col) abort
  let lnum = a:first
  let offset = a:col - 1
  while lnum <= a:last
    let [_, start, end] = matchstrpos(getline(lnum), '\m{{\s*[^{}[:space:]][^{}]*}}', offset)
    if start >= 0
      " Convert zero-based byte offsets to inclusive cursor columns.
      return [lnum, start + 1, end]
    endif
    let lnum += 1
    let offset = 0
  endwhile
  return []
endfunction

function! s:select_hint(hint) abort
  if empty(a:hint)
    return
  endif
  let [lnum, start, end] = a:hint
  call cursor(lnum, start)
  " Open any enclosing folds and enter characterwise Select mode.
  normal! zvgh
  call cursor(lnum, end + (&selection ==# 'exclusive'))
endfunction

function! s:next_hint() abort
  if !&modifiable
    return
  endif
  let lnum = line('.')
  let column = col('.')
  let selecting = index(['s', 'S', "\<C-S>"], mode()) >= 0
  if selecting
    " A backwards selection ends at the anchor.
    if line('v') > lnum || (line('v') == lnum && col('v') > column)
      let lnum = line('v')
      let column = col('v')
    endif
    if mode() ==# 'S'
      let column = strlen(getline(lnum)) + 1
    elseif &selection !=# 'exclusive'
      let column += 1
    endif
  endif
  let hint = s:find_hint(lnum, line('$'), column)
  if empty(hint)
    let hint = s:find_hint(1, lnum, 1)
  endif
  if empty(hint)
    return
  endif
  " Leave Insert or Select mode only when there is a destination.
  if mode() ==# 'i' || selecting
    let command = expand('<SID>') . 'select_hint(' . string(hint) . ')'
    call feedkeys("\<Esc>\<Cmd>call " . command . "\<CR>", 'in')
  else
    call s:select_hint(hint)
  endif
endfunction

function! s:select_draft_hint() abort
  let tmpdir = empty($TMPDIR) ? '/tmp' : $TMPDIR
  if &modifiable && resolve(expand('%:p:h')) ==# resolve(fnamemodify(tmpdir, ':p:h'))
    call s:select_hint(s:find_hint(1, line('$'), 1))
  endif
endfunction

function! s:insert(name) abort
  if !&modifiable
    echohl ErrorMsg
    echomsg 'snip: current buffer is not modifiable'
    echohl None
    return
  endif
  let lines = s:run('-- ' . shellescape(a:name))
  if empty(lines)
    return
  endif
  if line('$') == 1 && getline(1) =~# '^\s*$'
    let first = 1
    call setline(first, lines)
  else
    let first = line('.') + 1
    call append(first - 1, lines)
  endif
  call cursor(first, 1)
  call s:select_hint(s:find_hint(first, first + len(lines) - 1, 1))
endfunction

function! s:copy(name) abort
  call s:run('--copy -- ' . shellescape(a:name))
endfunction

function! s:list() abort
  let lines = s:run('--list')
  for line in lines
    echomsg line
  endfor
endfunction

function! s:pick(sink) abort
  if !exists('*fzf#run')
    echohl ErrorMsg
    echomsg 'snip: fzf.vim is required for the picker'
    echohl None
    return
  endif
  let names = s:run('--list')
  if empty(names)
    return
  endif
  let preview = shellescape(s:bin()) . ' -- {}'
  let options = {
        \ 'source': names,
        \ 'sink': a:sink,
        \ 'options': ['--prompt', 'snip> ', '--scheme', 'path',
        \             '--preview', preview, '--preview-window', 'right:50%'],
        \ }
  call fzf#run(fzf#wrap('snip', options))
endfunction

function! s:snip(name) abort
  if empty(a:name)
    call s:pick(function('s:insert'))
  else
    call s:insert(a:name)
  endif
endfunction

function! s:snip_copy(name) abort
  if empty(a:name)
    call s:pick(function('s:copy'))
  else
    call s:copy(a:name)
  endif
endfunction

function! SnipComplete(arglead, cmdline, cursorpos) abort
  let names = systemlist(shellescape(s:bin()) . ' --list 2>&1')
  if v:shell_error
    return []
  endif
  return filter(names, 'stridx(v:val, a:arglead) == 0')
endfunction

command! -nargs=? -complete=customlist,SnipComplete Snip call s:snip(<q-args>)
command! -nargs=? -complete=customlist,SnipComplete SnipCopy call s:snip_copy(<q-args>)
command! -nargs=0 SnipList call s:list()

" Set g:snip_next_key before loading the plugin, or use '' to disable the mapping.
let s:next_key = get(g:, 'snip_next_key', '<C-J>')
for s:mode in ['n', 'i', 's']
  if !empty(s:next_key) && empty(maparg(s:next_key, s:mode))
    execute s:mode . 'noremap <silent> ' . s:next_key . ' <Cmd>call <SID>next_hint()<CR>'
  endif
endfor

augroup snip_draft
  autocmd!
  autocmd VimEnter snip-* call <SID>select_draft_hint()
augroup END
