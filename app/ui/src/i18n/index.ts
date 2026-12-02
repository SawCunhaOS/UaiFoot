import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import careerPtBr from './pt-BR/career.json';
import commonPtBr from './pt-BR/common.json';
import inboxPtBr from './pt-BR/inbox.json';
import inicioPtBr from './pt-BR/inicio.json';
import navPtBr from './pt-BR/nav.json';
import novoJogoPtBr from './pt-BR/novoJogo.json';
import propostasPtBr from './pt-BR/propostas.json';
import settingsPtBr from './pt-BR/settings.json';

export const resources = {
  'pt-BR': {
    common: commonPtBr,
    nav: navPtBr,
    settings: settingsPtBr,
    novoJogo: novoJogoPtBr,
    inicio: inicioPtBr,
    propostas: propostasPtBr,
    inbox: inboxPtBr,
    career: careerPtBr,
  },
} as const;

if (!i18n.isInitialized) {
  void i18n.use(initReactI18next).init({
    resources,
    lng: 'pt-BR',
    fallbackLng: 'pt-BR',
    defaultNS: 'nav',
    ns: ['nav', 'common', 'settings', 'novoJogo', 'inicio', 'propostas', 'inbox', 'career'],
    interpolation: {
      escapeValue: false,
    },
    react: {
      useSuspense: false,
    },
  });
}

export { i18n };
export default i18n;
