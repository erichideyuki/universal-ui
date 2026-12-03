// App de demonstração sem framework, em script clássico (ES2017), para rodar também onde não há módulos.
(function () {
  var app = document.querySelector('uui-app');
  var q = function (id) { return app.querySelector('[data-testid="' + id + '"]'); };
  var todosEl = q('todos');
  var nextId = 1;

  // Assume as tarefas que já vieram no HTML.
  var todos = Array.prototype.map.call(todosEl.querySelectorAll('[data-testid="todo"]'), function (row) {
    var box = row.querySelector('uui-checkbox');
    return { id: nextId++, text: box.textContent.trim(), done: box.hasAttribute('checked'), row: row };
  });
  todos.forEach(wire);

  function wire(todo) {
    var box = todo.row.querySelector('uui-checkbox');
    box.addEventListener('change', function () { todo.done = box.checked; render(); });
    todo.row.querySelector('uui-button').addEventListener('click', function () {
      todos = todos.filter(function (t) { return t !== todo; });
      render();
    });
  }

  function createRow(todo) {
    var row = document.createElement('uui-row');
    row.setAttribute('data-testid', 'todo');
    row.setAttribute('justify', 'between');
    var box = document.createElement('uui-checkbox');
    box.textContent = todo.text;
    var remove = document.createElement('uui-button');
    remove.setAttribute('variant', 'text');
    remove.textContent = 'Remover';
    row.appendChild(box);
    row.appendChild(remove);
    todo.row = row;
    wire(todo);
  }

  function render() {
    var done = todos.filter(function (t) { return t.done; }).length;
    var pending = todos.length - done;
    q('title').textContent = 'Tarefas (' + todos.length + ')';
    q('summary').textContent = done + ' de ' + todos.length + ' concluídas';
    q('card-body').textContent = 'Você tem ' + pending + ' tarefas pendentes.';
    // Reconcilia por chave: move as linhas que existem, tira as que saíram.
    var keep = todos.map(function (t) { return t.row; });
    Array.prototype.slice.call(todosEl.children).forEach(function (child) {
      if (keep.indexOf(child) < 0) todosEl.removeChild(child);
    });
    todos.forEach(function (t) {
      t.row.querySelector('uui-checkbox').checked = t.done;
      todosEl.appendChild(t.row);
    });
    if (todos.length === 0) {
      var empty = document.createElement('uui-text');
      empty.setAttribute('data-testid', 'empty');
      empty.textContent = 'Nenhuma tarefa';
      todosEl.appendChild(empty);
    }
  }

  function add() {
    var input = q('new');
    var text = input.value.trim();
    if (!text) return;
    var todo = { id: nextId++, text: text, done: false };
    createRow(todo);
    todos.push(todo);
    input.value = '';
    render();
  }

  q('add').addEventListener('click', add);
  q('new').addEventListener('keydown', function (e) { if (e.key === 'Enter') add(); });
  q('reverse').addEventListener('click', function () { todos.reverse(); render(); });
  q('card-action').addEventListener('click', function () {
    todos = todos.filter(function (t) { return !t.done; });
    render();
  });

  // Lista virtual: o elemento diz a faixa visível e a página cria só essas linhas.
  var list = q('list');
  var items = {};
  function renderRange(range) {
    Object.keys(items).forEach(function (key) {
      if (key < range.start || key >= range.end) { list.removeChild(items[key]); delete items[key]; }
    });
    for (var i = range.start; i < range.end; i++) {
      if (items[i]) continue;
      var item = document.createElement('uui-list-item');
      item.setAttribute('index', i);
      var text = document.createElement('uui-text');
      text.textContent = 'Registro ' + (i + 1);
      item.appendChild(text);
      list.appendChild(item);
      items[i] = item;
    }
  }
  list.addEventListener('uui-range', function (e) { renderRange(e.detail); });

  // O resultado da carga vai para o título da página: é o que dá para ler num navegador remoto sem console.
  window.addEventListener('error', function (e) { document.title += ' · erro: ' + e.message; });
  window.uui.start().then(
    function () { document.title += ' · pronto'; },
    function (err) { document.title += ' · falhou: ' + err; }
  );
})();
