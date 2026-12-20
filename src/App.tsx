import { useEffect, useRef } from "react";
import "./App.css";
import { secureStorage } from "./utils/storageservice";
import { gitCredentialsSave, GITHUB_BASE_URL } from "./vars";
import { getCurrent, onOpenUrl } from '@tauri-apps/plugin-deep-link';
import { openUrl } from '@tauri-apps/plugin-opener';

function App() {
  const formRef = useRef<HTMLFormElement>(null)

  const retrieveCredentials = async () => {
    const clientId = await secureStorage.get(gitCredentialsSave.clientId)
    const clientSecret = await secureStorage.get(gitCredentialsSave.clientSecret)
    formRef.current!['client_id'].value = clientId
    formRef.current!['client_secret'].value = clientSecret
  }

  const listenDeepLinks = async () => {
    const handleDeepLink = (urls: string[]) => {
      console.log('deep link:', urls);
    };

    await onOpenUrl(handleDeepLink);

    const startUrls = await getCurrent();
    if (startUrls) {
      handleDeepLink(startUrls);
    }
  }

  useEffect(() => {
    retrieveCredentials()
    listenDeepLinks().catch((error) => {
      console.error('Failed to listen for deep links:', error);
    });
  }, [])

  const onAuth = async ({ client_id, client_secret }: {
    client_id: string,
    client_secret: string
  }) => {
    const redirect_uri = "gittasks://auth/callback"
    await secureStorage.set(gitCredentialsSave.clientId, client_id)
    await secureStorage.set(gitCredentialsSave.clientSecret, client_secret)
    const state = crypto.randomUUID();
    sessionStorage.setItem("github_oauth_state", state);

    const authUrl = `${GITHUB_BASE_URL}/login/oauth/authorize?${new URLSearchParams({
      client_id,
      redirect_uri: redirect_uri,
      scope: "read:user user:email",
      state,
      response_type: "code",
    }).toString()}`;

    await openUrl(authUrl);
    console.log('abierta la web', authUrl)

    /*const tokenData = await githubOAuthRequest(GITHUB_BASE_URL + "/login/oauth/access_token", {
      client_id: client_id,
      client_secret: client_secret,
      code: "CODIGO_TEMPORAL",
      redirect_uri: redirect_uri,
      response_type: "code",
    });
    console.log(tokenData)*/
  }
  return (
    <form ref={formRef} name="gitauth" onSubmit={(e) => {
      e.preventDefault()
      const data = Object.fromEntries(new FormData(e.target))
      onAuth(data as any)
    }}>
      <div>
        <label htmlFor="client_id">Client Id</label>
        <input id="client_id" name="client_id" type="text" />
      </div>
      <div>
        <label htmlFor="client_secret">Client secret</label>
        <input id="client_secret" name="client_secret" type="text" />
      </div>
      <button type="submit">Autenticar por github</button>
    </form>
  );
}

export default App;
