<h1 align="center">
  <img src="public/mangodisk.svg" width="40" alt="Ícone do MangoDisk"> MangoDisk
</h1>

<p align="center">Aplicativo de código aberto para limpeza de disco e análise de armazenamento no <b>macOS</b>, <b>Windows</b> e <b>Linux</b></p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · Português (Brasil)
</p>

<p align="center">
  <a href="https://github.com/harry0703/MangoDisk/releases/latest"><img alt="Versão mais recente" src="https://img.shields.io/github/v/release/harry0703/MangoDisk?display_name=tag&sort=semver"></a>
  <img alt="Compatível com macOS" src="https://img.shields.io/badge/macOS-supported-111827?logo=apple&logoColor=white">
  <img alt="Compatível com Windows" src="https://img.shields.io/badge/Windows-supported-2563eb?logo=windows&logoColor=white">
  <img alt="Compatível com Linux" src="https://img.shields.io/badge/Linux-supported-f59e0b?logo=linux&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white">
  <img alt="Mecanismo em Rust" src="https://img.shields.io/badge/core-Rust-b7410e?logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://mangodisk.app/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/dark-00-overview.jpg">
      <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/light-00-overview.jpg">
      <img src="https://assets.mangodisk.app/images/screenshots/pt-br/light-00-overview.jpg" width="1200" alt="Visão geral do MangoDisk em português do Brasil no macOS">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://mangodisk.app/download">
    <img src="https://img.shields.io/badge/Baixar%20MangoDisk-238636?style=for-the-badge" alt="Baixar MangoDisk">
  </a>
  <br>
  <a href="https://github.com/harry0703/MangoDisk/releases/latest">Versões no GitHub</a> · <a href="#download-e-instalação">Guia de instalação</a>
</p>

## O que você pode fazer com o MangoDisk

### Armazenamento

#### 1. Limpeza profunda

Encontre caches, arquivos de compilação e modelos de IA que aplicativos e ferramentas de desenvolvimento deixaram no disco, inclusive em pastas ocultas.

- **Caches do sistema e do usuário** — libere espaço ocupado por arquivos temporários, dados de diagnóstico e caches que podem ser recriados.
- **Caches de aplicativos** — remova caches, logs, pacotes de atualização e arquivos temporários de aplicativos.
- **Dados de navegadores** — limpe caches e dados temporários de sites no Chrome, Edge, Firefox, Brave, Arc, Opera e em outros navegadores.
- **Ferramentas de desenvolvimento e Xcode** — limpe caches de gerenciadores de pacotes, IDEs e compiladores, além de dados de desenvolvimento do Xcode.
- **Caches de contêineres** — remova caches de compilação sem uso e outros dados que o Docker e ferramentas semelhantes podem recriar.
- **Arquivos gerados por projetos** — libere espaço ocupado por dependências, caches e pastas de compilação que podem ser recriados em projetos Node.js, Rust, Gradle, Swift, Python, .NET, Godot, CMake e outros.
- **Ferramentas de IA** — remova caches, logs antigos e downloads temporários de aplicativos como ChatGPT, Codex e Claude.
- **Modelos de IA** — confira quanto espaço os modelos locais ocupam no Ollama, LM Studio, Hugging Face e ComfyUI. Você escolhe quais excluir e precisará baixar de novo os modelos que quiser usar.
- **Otimização de aplicativos** — reduza o espaço ocupado pelos aplicativos compatíveis e continue usando-os normalmente.

Use a seleção recomendada ou revise os itens um por um. Antes de limpar, confira quanto espaço pode liberar.

#### 2. Arquivos grandes

Encontre os arquivos que mais ocupam espaço, como vídeos, instaladores antigos e arquivos compactados, sem precisar abrir pasta por pasta.

#### 3. Arquivos duplicados

O MangoDisk compara o conteúdo dos arquivos para encontrar cópias idênticas, mesmo quando os nomes são diferentes. A seleção inteligente preserva pelo menos uma cópia de cada grupo.

#### 4. Análise de disco

##### Distribuição do espaço

Veja o que ocupa espaço no disco. Alterne entre o **mapa de espaço (Treemap)** e o **gráfico radial hierárquico (Sunburst)**, ajuste quantos níveis de pastas aparecem e use a lista para chegar aos maiores arquivos e pastas.

##### Alterações de espaço

Quer saber onde foi parar o espaço livre? Ative o histórico de análises e compare dois resultados do mesmo disco ou pasta para ver o que aumentou ou diminuiu de tamanho. Depois de uma limpeza, faça uma nova análise para conferir onde você liberou espaço.

### Privacidade e segurança

#### 5. Limpeza de rastros

Apague históricos de navegação e pesquisa, cookies, itens recentes e o conteúdo da área de transferência para remover rastros de atividade deixados por navegadores, aplicativos e pelo sistema.

### Ferramentas do sistema

#### 6. Desinstalação de aplicativos e limpeza de arquivos residuais

Remova aplicativos junto com seus caches, configurações e arquivos residuais. O MangoDisk toma cuidados adicionais em locais que podem conter arquivos pessoais.

#### 7. Itens de inicialização

Desative itens desnecessários da inicialização para acelerar a partida do sistema e reduzir a atividade em segundo plano. Você pode reativá-los quando precisar.

#### 8. Otimização do sistema

Ajuste as configurações do sistema para melhorar o desempenho, aumentar a privacidade ou adaptar o ambiente à sua forma de trabalhar.

#### 9. Manutenção do sistema

Resolva problemas comuns de busca, ícones, áudio ou rede pela interface, sem precisar investigar cada problema manualmente ou executar comandos.

#### 10. Menus de contexto (Windows)

Veja as opções do menu do botão direito por local ou aplicativo. Você pode desativar, restaurar ou remover as entradas compatíveis e personalizar o menu para cada tipo de arquivo.

Adicione atalhos para ações do dia a dia, como copiar um caminho, abrir o terminal ou iniciar ferramentas do sistema.

### Atividade

#### 11. Histórico de operações

Consulte limpezas e alterações anteriores no sistema. Veja quanto espaço você liberou, quais ações foram concluídas e o que ainda precisa de atenção.

## Monitoramento do sistema

Acompanhe em tempo real o uso de CPU, GPU, memória, rede e disco. Em equipamentos compatíveis, confira também a temperatura, o consumo de energia, o estado da bateria e a saúde do disco.

Acompanhe os indicadores na barra de menus, na barra de tarefas, na área de notificação ou em uma janela flutuante. Escolha quais dados aparecem e como são exibidos.

## Explicações com IA

Ficou em dúvida sobre para que serve um item ou o que pode acontecer ao alterá-lo? Abra a explicação ao lado dele. A IA usa a descrição do item e os resultados da análise para explicar sua função e o que vale considerar antes de agir.

O recurso está disponível nas regras integradas da Limpeza profunda e nos módulos Limpeza de rastros, Itens de inicialização, Otimização do sistema e Manutenção do sistema.

## Capturas de tela

<p align="center">
  <strong>Limpeza profunda</strong><br>
  <sub>Remova caches acumulados, arquivos de compilação e modelos de IA que você não usa mais</sub>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/dark-01-deep-cleanup.jpg">
    <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/light-01-deep-cleanup.jpg">
    <img src="https://assets.mangodisk.app/images/screenshots/pt-br/light-01-deep-cleanup.jpg" width="1200" alt="Limpeza profunda do MangoDisk com os caches do usuário selecionados">
  </picture>
</p>

<p align="center">
  <strong>Distribuição do espaço</strong><br>
  <sub>Veja o que ocupa espaço e encontre os maiores arquivos e pastas</sub>
</p>

<p align="center">
  <a href="https://assets.mangodisk.app/images/screenshots/pt-br/light-05-disk-space-analysis.jpg" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/dark-05-disk-space-analysis.jpg">
      <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/light-05-disk-space-analysis.jpg">
      <img src="https://assets.mangodisk.app/images/screenshots/pt-br/light-05-disk-space-analysis.jpg" width="1200" alt="Mapa de espaço do MangoDisk com a lista de arquivos aberta">
    </picture>
  </a>
</p>

<p align="center">
  <strong>Alterações de espaço</strong><br>
  <sub>Compare duas análises para ver o que mudou no uso do disco</sub>
</p>

<p align="center">
  <a href="https://assets.mangodisk.app/images/screenshots/pt-br/light-05-disk-space-analysis-space-changes.jpg" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/dark-05-disk-space-analysis-space-changes.jpg">
      <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/light-05-disk-space-analysis-space-changes.jpg">
      <img src="https://assets.mangodisk.app/images/screenshots/pt-br/light-05-disk-space-analysis-space-changes.jpg" width="1200" alt="Comparação do espaço ocupado por pastas em duas análises do MangoDisk">
    </picture>
  </a>
</p>

<p align="center">
  <strong>Monitoramento do sistema</strong><br>
  <sub>Acompanhe o uso de CPU, memória, rede e disco em um só lugar</sub>
</p>

<p align="center">
  <a href="https://assets.mangodisk.app/images/screenshots/pt-br/light-system-monitoring-cpu-memory-disk.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/dark-system-monitoring-cpu-memory-disk.jpg?ver=3.0.0">
      <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/pt-br/light-system-monitoring-cpu-memory-disk.jpg?ver=3.0.0">
      <img src="https://assets.mangodisk.app/images/screenshots/pt-br/light-system-monitoring-cpu-memory-disk.jpg?ver=3.0.0" width="1200" alt="Barra de menus do macOS e painéis do MangoDisk para monitorar CPU, memória e disco">
    </picture>
  </a>
</p>

<table>
  <tr>
    <td width="50%" align="center">
      <strong>Arquivos grandes</strong><br>
      <sub>Encontre os arquivos que mais ocupam espaço</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-02-large-file-cleanup.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-02-large-file-cleanup.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-02-large-file-cleanup.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-02-large-file-cleanup.jpg?ver=3.0.0" width="100%" alt="Lista de arquivos grandes no MangoDisk">
        </picture>
      </a>
    </td>
    <td width="50%" align="center">
      <strong>Arquivos duplicados</strong><br>
      <sub>Remova arquivos duplicados e preserve pelo menos uma cópia de cada grupo</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-03-duplicate-cleanup.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-03-duplicate-cleanup.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-03-duplicate-cleanup.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-03-duplicate-cleanup.jpg?ver=3.0.0" width="100%" alt="Lista de arquivos duplicados no MangoDisk">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <strong>Itens de inicialização</strong><br>
      <sub>Desative itens desnecessários na inicialização</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-06-startup-items.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-06-startup-items.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-06-startup-items.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-06-startup-items.jpg?ver=3.0.0" width="100%" alt="Tela de gerenciamento dos itens de inicialização do MangoDisk">
        </picture>
      </a>
    </td>
    <td width="50%" align="center">
      <strong>Desinstalação de aplicativos</strong><br>
      <sub>Remova aplicativos e os arquivos que eles deixam no disco</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-04-app-uninstaller.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-04-app-uninstaller.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-04-app-uninstaller.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-04-app-uninstaller.jpg?ver=3.0.0" width="100%" alt="Tela de desinstalação de aplicativos do MangoDisk">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <strong>Otimização do sistema</strong><br>
      <sub>Ajuste o sistema para melhorar o desempenho e a privacidade no dia a dia</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-07-system-optimization.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-07-system-optimization.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-07-system-optimization.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-07-system-optimization.jpg?ver=3.0.0" width="100%" alt="Opções de otimização do sistema no MangoDisk">
        </picture>
      </a>
    </td>
    <td width="50%" align="center">
      <strong>Manutenção do sistema</strong><br>
      <sub>Resolva problemas comuns do sistema</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-08-system-maintenance.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-08-system-maintenance.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-08-system-maintenance.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-08-system-maintenance.jpg?ver=3.0.0" width="100%" alt="Tarefas de manutenção do sistema no MangoDisk">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <strong>Limpeza de rastros</strong><br>
      <sub>Apague rastros deixados por navegadores, aplicativos e pelo sistema</sub><br><br>
      <a href="https://assets.mangodisk.app/images/screenshots/en/light-09-privacy-cleanup.jpg?ver=3.0.0" target="_blank" rel="noopener noreferrer">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.mangodisk.app/images/screenshots/en/dark-09-privacy-cleanup.jpg?ver=3.0.0">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.mangodisk.app/images/screenshots/en/light-09-privacy-cleanup.jpg?ver=3.0.0">
          <img src="https://assets.mangodisk.app/images/screenshots/en/light-09-privacy-cleanup.jpg?ver=3.0.0" width="100%" alt="Tela de limpeza de rastros no MangoDisk">
        </picture>
      </a>
    </td>
  </tr>
</table>

## Segurança e regras de limpeza

> [!IMPORTANT]
> **O MangoDisk prioriza a segurança dos seus dados.**
>
> As regras de limpeza e as otimizações do sistema passam por testes em sistemas reais, com limites de atuação definidos antes de serem disponibilizadas.

Por padrão, as análises são feitas em modo somente leitura. Antes de limpar, excluir arquivos, desinstalar aplicativos ou alterar configurações do sistema pela interface, o MangoDisk mostra o que será afetado e pede sua confirmação. Os resultados ficam no Histórico de operações.

O módulo de otimização usa opções integradas e testadas. O MangoDisk confere o resultado após aplicar cada ajuste e avisa com antecedência sobre riscos, necessidade de acesso de administrador ou reinicialização.

O MangoDisk mantém suas próprias regras de limpeza. Projetos de terceiros ajudam a identificar o que vale investigar. Cada regra nova é conferida com base em fontes confiáveis e testada em sistemas reais antes de ser incluída.

As regras e o histórico de alterações são públicos. [Consulte as regras de limpeza do MangoDisk](https://github.com/harry0703/MangoDisk/tree/main/src-tauri/crates/mangodisk-core/rules).

### Antes de começar

> [!CAUTION]
>
> 1. Limpezas, exclusões permanentes e desinstalações podem ser irreversíveis. Confira os itens selecionados e faça backup dos dados importantes antes de continuar.
> 2. Antes de fazer manutenção ou alterar itens de inicialização e configurações do sistema, verifique para que serve cada item e o que pode mudar.
> 3. Algumas otimizações podem afetar a segurança, a privacidade, a autonomia da bateria ou as atualizações do sistema.

## Download e instalação

Baixe o MangoDisk na [página oficial de downloads](https://mangodisk.app/download) ou no [GitHub Releases](https://github.com/harry0703/MangoDisk/releases/latest). Siga as instruções para seu sistema.

### macOS

**Requisito** — macOS Monterey 12.5 ou posterior.

**Pelo Homebrew**

```sh
brew install --cask harry0703/tap/mangodisk
```

**Instalação manual** — baixe o DMG na [página oficial de downloads](https://mangodisk.app/download), abra o arquivo e arraste o MangoDisk para a pasta Aplicativos.

### Windows

**Requisito** — Windows 10 de 64 bits ou posterior.

**Pelo PowerShell**

```powershell
irm https://get.mangodisk.app | iex
```

**Pelo WinGet**

```powershell
winget install --id MangoDisk.MangoDisk --exact --source winget
```

**Instalação manual** — baixe o instalador do Windows na [página oficial de downloads](https://mangodisk.app/download) e siga as instruções na tela.

### Linux

**Recomendado** — Ubuntu 22.04 LTS ou posterior, em x64 ou ARM64.

O MangoDisk está disponível como pacote `.deb`, AppImage e pacote Flatpak. A compatibilidade com outras distribuições depende das bibliotecas do sistema e do ambiente gráfico.

**Pelo Homebrew** — use uma versão recente do Homebrew em um sistema com ambiente gráfico.

```sh
brew install --cask harry0703/tap/mangodisk
```

**Pelo terminal no Debian ou Ubuntu** — o comando detecta sua arquitetura e instala o pacote `.deb` mais recente para ela.

```sh
curl -fsSL https://get.mangodisk.app/linux | bash
```

**Instalação manual** — escolha o pacote da sua arquitetura na [página oficial de downloads](https://mangodisk.app/download).

- **Debian e Ubuntu** — instale o pacote `.deb` correspondente à sua arquitetura.
- **Flatpak** — baixe o pacote `.flatpak` da sua arquitetura em [GitHub Releases](https://github.com/harry0703/MangoDisk/releases/latest) e execute `flatpak install --user ./MangoDisk-<version>-linux-x64.flatpak`. O sandbox pode limitar a manutenção do sistema, os itens de inicialização e a desinstalação de aplicativos; para atualizar, instale o pacote mais recente por cima. Consulte [flatpak/README.md](flatpak/README.md).
- **Outras distribuições** — experimente o AppImage. Dê permissão de execução ao arquivo e abra-o.

## Linha de comando (CLI)

Use o MangoDisk no terminal ou em scripts com o mesmo mecanismo de limpeza do aplicativo para desktop.

### macOS

**Pelo Homebrew**

```sh
brew install harry0703/tap/mangodisk-cli
```

### Windows

**Pelo PowerShell**

```powershell
irm https://get.mangodisk.app/cli | iex
```

**Pelo WinGet**

```powershell
winget install --id MangoDisk.CLI --exact --source winget
```

### Linux

Ainda não há versões independentes da CLI prontas para download no Linux. É necessário compilá-la localmente. Siga as instruções de [compilação a partir do código-fonte](#compilação-a-partir-do-código-fonte).

### Exemplos de uso

Se o terminal não reconhecer `mangodisk` logo após a instalação, abra uma nova janela. Confira a versão instalada com este comando:

```sh
mangodisk --version
```

```sh
# Consulte o que pode ser limpo sem alterar os arquivos
mangodisk clean

# Faça a limpeza com a mesma seleção inteligente do aplicativo para desktop
mangodisk clean --apply

# Simule a limpeza de todos os itens selecionáveis sem excluir arquivos
mangodisk clean --apply --selection all --dry-run

# Gere um resultado em JSON para usar em scripts
mangodisk clean --format json --no-progress
```

Por padrão, `mangodisk clean` apenas analisa os arquivos em modo somente leitura. Se você for executar uma limpeza em um ambiente não interativo, use `--yes` para confirmar. Veja todas as opções com este comando:

```sh
mangodisk clean --help
```

## Apoie o MangoDisk

O MangoDisk é gratuito, tem código aberto e não exibe anúncios. Todos os recursos principais são gratuitos para uso pessoal e comercial, sob a licença GPL-3.0.

Se o MangoDisk é útil para você, considere [tornar-se apoiador](https://mangodisk.app/supporter) para contribuir com o desenvolvimento contínuo do projeto e ter acesso ao serviço de IA na nuvem do MangoDisk.

## Compilação a partir do código-fonte

### Pré-requisitos

- Node.js 24 LTS
- pnpm 11.13.1
- Rust estável

Consulte os [pré-requisitos do Tauri 2](https://v2.tauri.app/start/prerequisites/) para instalar as dependências da sua plataforma.

### Baixar o código e executar o aplicativo

```sh
git clone https://github.com/harry0703/MangoDisk.git
cd MangoDisk
pnpm install --frozen-lockfile
pnpm tauri:dev
```

### Executar as verificações obrigatórias

```sh
pnpm check
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-core
```

### Gerar o instalador do aplicativo

```sh
pnpm tauri:build
```

### Compilar a CLI

```sh
pnpm cli:build
```

As compilações locais servem para desenvolvimento e verificação. O processo oficial de publicação cuida da assinatura, da notarização e dos metadados de atualização.

## Como contribuir

Relatos de problemas, regras de limpeza, correções e novos recursos são bem-vindos. Antes de começar, leia o [guia de contribuição](CONTRIBUTING.md) e as [orientações do repositório](AGENTS.md).

Para ampliar a cobertura da limpeza de rotina, use regras declarativas em TOML, validadas durante a compilação. Consulte o [guia das regras](src-tauri/crates/mangodisk-core/rules/README.md) para entender o esquema, os limites de segurança e as verificações necessárias.

Antes de enviar uma alteração, execute pelo menos estas verificações:

```sh
pnpm check
cargo test --manifest-path src-tauri/Cargo.toml -p mangodisk-core
```

Comunique vulnerabilidades de forma privada pelo GitHub Security Advisories, conforme a [política de segurança](SECURITY.md). Não abra issues públicas para relatar vulnerabilidades de segurança.

## Tecnologias utilizadas

- [Tauri 2](https://tauri.app/) para executar o aplicativo no desktop e integrá-lo ao sistema.
- [Rust](https://www.rust-lang.org/) para análise, acesso ao sistema de arquivos, verificações de segurança e execução da limpeza.
- [Vue 3](https://vuejs.org/) e [TypeScript](https://www.typescriptlang.org/) para a interface do aplicativo.

## Licença

O código do MangoDisk é distribuído sob a [GNU General Public License v3.0](https://github.com/harry0703/MangoDisk/blob/main/LICENSE). Os componentes de terceiros seguem suas próprias licenças.
