; Ganchos do instalador do Otimiza (MASTER-PLAN, item 6): ao desinstalar, oferece desfazer o que o Otimiza mudou no
; PC. O próprio programa faz o trabalho (`pc-optimizer.exe --restaurar-tudo`, ver src/modules/windows/restaurar.rs) e
; mostra o resultado; aqui só se pergunta, se chama e se decide se a desinstalação continua.
;
; - Na ATUALIZAÇÃO o instalador novo roda este desinstalador com /UPDATE: nada é desfeito, as mudanças seguem valendo.
; - Silencioso (/S) ou passivo (/P): não pergunta e não desfaz; quem desinstala por script decide por si.
; - Este gancho roda ANTES de o desinstalador pedir para fechar o Otimiza: por isso pede aqui mesmo, antes de chamar.
; - Desde a 1.0.16 a instalação é por máquina (Arquivos de Programas, que só o administrador grava; auditoria APP-2):
;   instalador e desinstalador já rodam como administrador. A pasta de dados continua sendo a do usuário
;   (`%APPDATA%\pc-optimizer`), e por isso o gancho do desinstalar volta ao contexto do usuário para achá-la.
; - `ExecShellWait` não devolve o código de saída: o programa o grava num arquivo na pasta de dados. Sem o arquivo
;   (permissão negada) ou com qualquer coisa além de 0, pergunta se desinstala mesmo assim; "Não" cancela.

!define OTIMIZA_RESULTADO "$APPDATA\pc-optimizer\restauracao-resultado.txt"

!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} $PassiveMode <> 1
    ; Por máquina, `$APPDATA` seria a pasta de todos (ProgramData): o histórico mora na do usuário.
    SetShellVarContext current
    IfSilent otimiza_fim_da_restauracao
    MessageBox MB_YESNO|MB_ICONQUESTION "Desfazer o que o Otimiza mudou neste PC antes de desinstalar?$\r$\n$\r$\nO Otimiza será fechado antes." IDNO otimiza_fim_da_restauracao
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    Delete "${OTIMIZA_RESULTADO}"
    ExecShellWait "runas" "$INSTDIR\${MAINBINARYNAME}.exe" '--restaurar-tudo --dados "$APPDATA"'
    StrCpy $R9 ""
    ClearErrors
    FileOpen $R8 "${OTIMIZA_RESULTADO}" r
    ${IfNot} ${Errors}
      FileRead $R8 $R9
      FileClose $R8
    ${EndIf}
    Delete "${OTIMIZA_RESULTADO}"
    ${If} $R9 != "0"
      MessageBox MB_YESNO|MB_ICONEXCLAMATION "O Otimiza não desfez tudo: a permissão foi negada, ou a mensagem anterior diz o que ficou.$\r$\n$\r$\nDesinstalar mesmo assim? Escolha Não para manter o Otimiza e desfazer pelo botão $\"Desfazer tudo$\"." IDYES otimiza_fim_da_restauracao
      Abort
    ${EndIf}
    otimiza_fim_da_restauracao:
    SetShellVarContext all
  ${EndIf}
!macroend

; ATUALIZAÇÃO com o Otimiza aberto COMO ADMINISTRADOR: o instalador (sem administrador) não consegue fechá-lo nem trocar o
; programa, e terminava sem erro com a versão velha no lugar (aconteceu com o dono em 09/10/2026: "instalei e não
; aparece"). Aqui ele confere de verdade se o processo ainda existe e não segue até ele fechar.
!macro NSIS_HOOK_PREINSTALL
  StrCpy $R7 0
  otimiza_confere_aberto:
    nsExec::ExecToStack 'cmd /c tasklist /NH /FI "IMAGENAME eq ${MAINBINARYNAME}.exe" | find /I "${MAINBINARYNAME}.exe"'
    Pop $R6
    Pop $R5
    ${If} $R6 == "0"
      IfSilent 0 otimiza_pergunta
        ; Silencioso: espera até 60 s e desiste, para não instalar pela metade.
        IntOp $R7 $R7 + 1
        ${If} $R7 > 30
          Abort
        ${EndIf}
        Sleep 2000
        Goto otimiza_confere_aberto
      otimiza_pergunta:
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "O Otimiza ainda está aberto (talvez na bandeja, perto do relógio, ou como administrador) e o Windows não deixa trocar o programa com ele rodando.$\r$\n$\r$\nFeche o Otimiza: clique com o botão direito no ícone da bandeja e saia, ou finalize $\"${MAINBINARYNAME}.exe$\" no Gerenciador de Tarefas (Ctrl+Shift+Esc). Depois clique em Repetir." IDRETRY otimiza_confere_aberto
      Abort
    ${EndIf}

  ; Quem vem da 1.0.15 ou antes tem a instalação por usuário (`%LOCALAPPDATA%\Otimiza`), numa pasta que qualquer programa
  ; da conta grava (APP-2). Ela sai daqui, SEM rodar o desinstalador dela: este instalador é administrador, e executar um
  ; arquivo daquela pasta seria justamente o ataque. Saem os arquivos que o instalador antigo pôs (só eles, pelo nome),
  ; os atalhos que apontam para o programa antigo e a entrada em "Aplicativos". Nada é desfeito no PC (as mudanças
  ; seguem valendo, como numa atualização) e os dados ficam no `%APPDATA%\pc-optimizer`.
  ; Só a pasta padrão da instalação por usuário: o caminho no HKCU é gravável por qualquer programa da conta, e não pode
  ; apontar este instalador (administrador) para apagar em outro lugar. Instalação antiga em pasta escolhida fica.
  SetShellVarContext current
  StrCpy $R5 "$LOCALAPPDATA\${PRODUCTNAME}"
  SetShellVarContext all
  ReadRegStr $R3 HKCU "${MANUPRODUCTKEY}" ""
  ReadRegStr $R4 HKCU "${UNINSTKEY}" "UninstallString"
  ${If} $R3 == $R5
  ${AndIf} $R4 != ""
  ${AndIf} $R3 != $INSTDIR
    SetShellVarContext current
    !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$R3\${MAINBINARYNAME}.exe"
    Pop $R2
    ${If} $R2 = 1
      Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    ${EndIf}
    !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$R3\${MAINBINARYNAME}.exe"
    Pop $R2
    ${If} $R2 = 1
      Delete "$DESKTOP\${PRODUCTNAME}.lnk"
    ${EndIf}
    SetShellVarContext all
    Delete "$R3\${MAINBINARYNAME}.exe"
    Delete "$R3\PresentMon.exe"
    Delete "$R3\PresentMon-LICENSE.txt"
    Delete "$R3\LICENCAS-DE-TERCEIROS.md"
    Delete "$R3\uninstall.exe"
    RMDir "$R3"
    DeleteRegKey HKCU "${UNINSTKEY}"
    DeleteRegKey HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"
  ${EndIf}
!macroend
