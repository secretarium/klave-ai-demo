import { SCP, Key } from '@secretarium/connector';
import fs from 'fs';
import { v4 as uuidv4 } from 'uuid';

let scp = undefined;

let requestCount = 0;
let scp_call_timeout  = 100000;

export const timedSCPCall = (request, result) => {
  //console.log(request)
  let requestId = "request_" + (++requestCount).toString() + request.dcapp + "-" + request.function;
  let prom = new Promise((resolve, reject) => {
    const tick = setTimeout(() => { reject('Request timed out ' + requestId) }, scp_call_timeout);
    const transaction = scp.newTx(
      request.dcapp,
      request.function,
      requestId,
      JSON.stringify(request.args)
    );
    transaction.onResult?.(result => console.log(`Request result: ${result}`));
    transaction.onError?.(error => console.error(`Transaction error: ${error}`));
    transaction.send().then((res) => {
      console.log(res)
      clearTimeout(tick)
      resolve(res)
      result.push(res)
    })
    .catch(reject)
  });

  return prom;
};

export const applyTransaction = async (request) => {
    console.log('Play transaction: ', request);

    const requestId = uuidv4();

    const transaction = scp.newTx(
      request.dcapp,
      request.function,
      requestId,
      JSON.stringify(request.args)
    );
    transaction.onResult?.(result => {
      console.log(`Request result: ${result.message}`)
    });
    transaction.onError?.(error => {
      console.error(`Transaction error: ${error.message}`)
    });    

    let results = undefined;
    try {
      results = await transaction.send();
    } catch (e) {
      console.log('Transaction Error: ', e);
    }
    return results;
};

export const applyQuery = async (request) => {
  console.log('Play query: ', request);

  const requestId = uuidv4();

  const query = scp.newQuery(
    request.dcapp,
    request.function,
    requestId,
    JSON.stringify(request.args)
  );

  query.onResult?.(result => {
    console.log(`Request result: ${result.message}`)
  });
  query.onError?.(error => {
    console.error(`Transaction error: ${error.message}`)
  });

  let results = undefined;
  try {
    results = await query.send();

  } catch (e) {
    console.log('Query Error: ', e);
  }
  return results;
};

export const applyQueryUntil = async (request, resolveCallback) => {
  console.log('Play query: ', request);

  const requestId = uuidv4();
  let callbackCallCount = 0;

  await new Promise(async (resolve, reject) => {

      await scp.newQuery(request.dcapp, request.function, requestId, JSON.stringify(request.args))
          .onResult(async (result) => {
              callbackCallCount++;
              
              const shouldStop = await resolveCallback(result);              
              if (shouldStop) {
                  console.log(`🔍 applyQueryUntil: Resolving promise (callback returned true)`);
                  resolve();
              } else {
              }
          })
          .onError((error) => {
              console.error(`Transaction error: ${error.message}`)
              reject(error);
          })
          .send()
  })
};

export const openSCP = async (klave_endpoint, connection_keypair, password) => {
  console.log('\n>> Opening SCP...');

  const encryptedKey = fs.readFileSync(connection_keypair);

  const key = await Key.importEncryptedKeyPair(JSON.parse(encryptedKey.toString()), password);

  // scp = new SCP({logger: console});
  scp = new SCP();

  try {
    await scp.connect(klave_endpoint, key);
    console.log('SCP Connection: Connected');
    return scp;
  } catch (e) {
    console.log(e);
    console.log('SCP Connection: Error');
    return null;
  }
};

export const closeSCP = () => {
    console.log('\n>> Closing SCP...');
    scp.close();
    console.log('SCP Connection: Closed');
}
