# DevDeck — macOS developer command center

Aplicativo local-first em Tauri 2, React 19, TypeScript e Rust. Não requer conta nem servidor.

## Executar no macOS

Pré-requisitos: Node.js 22+, Rust estável e Xcode Command Line Tools. Veja [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm install
npm run mac:dev
```

O primeiro comando instala as dependências; o segundo gera os ícones e inicia Vite + Tauri. Para gerar .app e .dmg, use `npm run mac:build`. O build não é assinado nem notarizado por padrão. Consulte [distribuição macOS](https://v2.tauri.app/distribute/macos-application-bundle/).

## Recursos
- Monitor de CPU, RAM, swap, discos, tráfego acumulado por interface e processos.
- Catálogo de pastas locais, inspeção Git somente leitura e abertura no Finder, Terminal ou VS Code.
- Snippets, checklist, notas, timer de foco e monitor HTTP manual.
- Menu bar, janela que pode ser escondida, atalho global Cmd+Shift+D e notificações.
- Persistência JSON local com substituição atômica, sem telemetria.

## Arquitetura
A webview React usa comandos Tauri tipados; Rust restringe operações nativas a funções específicas. Sem shell genérico, sem acesso amplo a arquivos pelo frontend. Dados em Application Support, sem criptografia: não armazene senhas ou tokens. Apenas URLs HTTP(S) cadastradas são consultadas quando o usuário solicita; redirecionamentos não são seguidos. O timer usa deadline persistida; notificações dependem de o processo permanecer aberto e da permissão do sistema.

## Testes
`npm run build` verifica TypeScript e gera o frontend. Após gerar ícones, `cargo test --manifest-path src-tauri/Cargo.toml` verifica a persistência. `npm test` executa testes de lógica de interface.

Documentação: [Tauri 2](https://v2.tauri.app/).
